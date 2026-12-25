//! What reaches a function through its callers: a deep `callers_of`, which
//! lists the places that use a caller as a value (#326, G10 H2), and the
//! nearest test, which goes past them.

use serde_json::{Value, json};

use crate::common::{Repo, answer, nearest_test};

/// chi's `middleware/throttle.go` in small: two tests call `ThrottleWithOpts`,
/// two more (and a benchmark) call it through `ThrottleBacklog`, and a test
/// under `_examples/` (which `go test ./...` skips) calls `ThrottleBacklog`
/// too. `Recoverer` is passed as a value by three tests (`r.Use(Recoverer)`),
/// one of them named after it, and calls `printPrettyStack`, which calls
/// `prettyStack.decorate` (G10 H2's chain, where it is `parse`). `Parse` has
/// a test named after it that never calls it.
fn middleware(label: &str) -> Repo {
    // One label per test: two repos made in the same microsecond share a name.
    let repo = Repo::new(label, false);
    repo.write("go.mod", "module example.com/mw\n\ngo 1.22\n");
    repo.write(
        "middleware/throttle.go",
        "package middleware\n\n\
         // Throttle limits.\nfunc Throttle(limit int) func() int {\n\treturn ThrottleWithOpts(limit, 0)\n}\n\n\
         // ThrottleBacklog limits with a backlog.\n\
         func ThrottleBacklog(limit, backlog int) func() int {\n\treturn ThrottleWithOpts(limit, backlog)\n}\n\n\
         // ThrottleWithOpts limits with options.\n\
         func ThrottleWithOpts(limit, backlog int) func() int {\n\treturn func() int {\n\t\treturn limit + backlog\n\t}\n}\n",
    );
    repo.write(
        "middleware/throttle_test.go",
        "package middleware\n\nimport \"testing\"\n\n\
         func TestThrottleBacklog(t *testing.T) {\n\tThrottleBacklog(1, 2)()\n}\n\n\
         func TestThrottleMaximum(t *testing.T) {\n\tThrottleBacklog(3, 3)()\n}\n\n\
         func TestThrottleRetryAfter(t *testing.T) {\n\tThrottleWithOpts(1, 0)()\n}\n\n\
         func TestThrottleCustomStatusCode(t *testing.T) {\n\tThrottleWithOpts(2, 0)()\n}\n\n\
         func BenchmarkThrottle(b *testing.B) {\n\tThrottleBacklog(1, 1)()\n}\n",
    );
    repo.write(
        "middleware/recoverer.go",
        "package middleware\n\n\
         // Recoverer recovers.\nfunc Recoverer(next func()) func() {\n\treturn func() {\n\t\tdefer func() {\n\t\t\tif recover() != nil {\n\t\t\t\tprintPrettyStack(nil)\n\t\t\t}\n\t\t}()\n\t\tnext()\n\t}\n}\n\n\
         type prettyStack struct{}\n\n\
         func (s prettyStack) decorate(debugStack []byte) int {\n\treturn len(debugStack)\n}\n\n\
         func printPrettyStack(debugStack []byte) {\n\tvar s prettyStack\n\ts.decorate(debugStack)\n}\n\n\
         // Parse parses.\nfunc Parse(s string) int {\n\treturn len(s)\n}\n",
    );
    repo.write(
        "middleware/recoverer_test.go",
        "package middleware\n\nimport \"testing\"\n\n\
         type router struct{ mws []func(func()) func() }\n\n\
         func (r *router) Use(mw func(func()) func()) {\n\tr.mws = append(r.mws, mw)\n}\n\n\
         func TestRecoverer(t *testing.T) {\n\tr := &router{}\n\tr.Use(Recoverer)\n}\n\n\
         func TestRecovererNoColor(t *testing.T) {\n\tr := &router{}\n\tr.Use(Recoverer)\n}\n\n\
         func TestRecovererAbortHandler(t *testing.T) {\n\tr := &router{}\n\tr.Use(Recoverer)\n}\n\n\
         func TestParse(t *testing.T) {\n\tif len(\"x\") != 1 {\n\t\tt.Fatal(\"len\")\n\t}\n}\n",
    );
    repo.write(
        "_examples/limits/main_test.go",
        "package main\n\nimport (\n\t\"testing\"\n\n\t\"example.com/mw/middleware\"\n)\n\n\
         func TestLimits(t *testing.T) {\n\tmiddleware.ThrottleBacklog(1, 1)()\n}\n",
    );
    repo.build();
    repo
}

/// The nearest test goes through callers and value uses, which count as
/// calls; a test named after a function it never calls is none of its tests.
#[test]
fn the_nearest_test_goes_through_callers_and_value_uses() {
    // dagayn: tests crates/dagayn-tools/src/findings.rs::nearest_test
    let repo = middleware("go-nearest-test");
    for (target, test, hops) in [
        (
            "middleware/throttle.go::ThrottleWithOpts",
            json!("middleware/throttle_test.go::TestThrottleCustomStatusCode"),
            json!(0),
        ),
        (
            "middleware/recoverer.go::prettyStack.decorate",
            json!("middleware/recoverer_test.go::TestRecoverer"),
            json!(3),
        ),
        ("middleware/recoverer.go::Parse", Value::Null, Value::Null),
    ] {
        let reach = nearest_test(&repo, target);
        assert_eq!(reach["nearest_test"], test, "{target}: {reach}");
        assert_eq!(reach["hops"], hops, "{target}: {reach}");
    }
}

/// G10 H2 (#326): a depth `callers_of` lists, at every hop, the places that
/// use a caller as a value, as its first hop does, and does not say that
/// no caller is missing while it does not walk past them.
#[test]
fn callers_of_with_depth_lists_value_uses_past_the_first_hop() {
    // dagayn: tests crates/dagayn-tools/src/query/mod.rs::query_graph
    let repo = middleware("go-depth-value-uses");
    let context = repo.context();
    let reply = answer(
        &context,
        "query_graph_tool",
        json!({
            "pattern": "callers_of",
            "target": "middleware/recoverer.go::prettyStack.decorate",
            "depth": 6,
        }),
    );
    let mut rows: Vec<(String, Value, Value, Value)> = reply["results"]
        .as_array()
        .expect("results")
        .iter()
        .map(|row| {
            (
                row["qualified_name"].as_str().unwrap_or("").to_string(),
                row["depth"].clone(),
                row["relation"].clone(),
                row["via"].clone(),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    let value_use = |test: &str| {
        (
            format!("middleware/recoverer_test.go::{test}"),
            json!(3),
            json!("references"),
            json!("middleware/recoverer.go::Recoverer"),
        )
    };
    assert_eq!(
        rows,
        [
            (
                "middleware/recoverer.go::Recoverer".to_string(),
                json!(2),
                Value::Null,
                json!("middleware/recoverer.go::printPrettyStack"),
            ),
            (
                "middleware/recoverer.go::printPrettyStack".to_string(),
                json!(1),
                Value::Null,
                Value::Null,
            ),
            value_use("TestRecoverer"),
            value_use("TestRecovererAbortHandler"),
            value_use("TestRecovererNoColor"),
        ],
        "{reply}"
    );
    let summary = reply["summary"].as_str().unwrap_or_default();
    assert!(!summary.contains("is missing"), "{summary}");
    assert!(
        summary.contains("3 use it or a caller as a value"),
        "{summary}"
    );
    assert!(summary.contains("does not go past"), "{summary}");
}

/// G10 C13 (#326): among tests at the same hop, a `Test` function is the
/// nearest before an `Example` or a `Benchmark`; equals still tie by name.
#[test]
fn the_nearest_test_is_a_test_function_before_an_example_or_benchmark() {
    // dagayn: tests crates/dagayn-tools/src/findings.rs::nearest_test
    let repo = Repo::new("go-nearest-test-over-example", false);
    repo.write("go.mod", "module example.com/demo\n\ngo 1.22\n");
    repo.write(
        "index.go",
        "package demo\n\n// Load is what the tests reach.\nfunc Load() int {\n\treturn 1\n}\n\n\
         // Seek calls Load.\nfunc Seek() int {\n\treturn Load()\n}\n",
    );
    repo.write(
        "index_test.go",
        "package demo\n\nimport \"testing\"\n\n\
         func ExampleSeek() {\n\tSeek()\n}\n\n\
         func BenchmarkSeek(b *testing.B) {\n\tSeek()\n}\n\n\
         func TestZeta(t *testing.T) {\n\tSeek()\n}\n\n\
         func TestSeeking(t *testing.T) {\n\tSeek()\n}\n",
    );
    repo.build();
    let reach = nearest_test(&repo, "index.go::Load");
    assert_eq!(
        reach["nearest_test"], "index_test.go::TestSeeking",
        "{reach}"
    );
    assert_eq!(reach["hops"], 1, "{reach}");
}

/// G10 H2 run 004 (#326): a `depth` above the maximum is walked at the
/// maximum, and the reply says so.
#[test]
fn callers_of_says_when_depth_is_capped() {
    // dagayn: tests crates/dagayn-tools/src/query/mod.rs::query_graph
    let repo = middleware("go-depth-capped");
    let context = repo.context();
    let walk = |depth: i64| {
        answer(
            &context,
            "query_graph_tool",
            json!({
                "pattern": "callers_of",
                "target": "middleware/throttle.go::ThrottleWithOpts",
                "depth": depth,
            }),
        )
    };
    let reply = walk(10);
    assert_eq!(reply["depth"], 6, "{reply}");
    assert_eq!(reply["depth_requested"], 10, "{reply}");
    let summary = reply["summary"].as_str().unwrap_or_default();
    assert!(
        summary.contains("depth 10 is above the maximum, 6"),
        "{summary}"
    );
    // At the maximum, nothing is said.
    let six = walk(6);
    assert!(six.get("depth_requested").is_none(), "{six}");
    let summary = six["summary"].as_str().unwrap_or_default();
    assert!(!summary.contains("maximum"), "{summary}");
}
