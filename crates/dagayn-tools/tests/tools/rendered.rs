//! The text an MCP client reads for a query or a search.

use dagayn_tools::{Context, Reply, call, mcp_reply};
use serde_json::{Value, json};

use crate::common::{Repo, answer};

fn read(repo: &Repo, name: &str, arguments: Value) -> String {
    let context = Context {
        runtime: Some(json!({})),
        ..repo.context()
    };
    let Reply { text, structured } = mcp_reply(&context, name, &arguments).expect("answer");
    // A client that finds `structuredContent` shows it instead of the text.
    assert_eq!(structured, None, "{text}");
    text
}

fn many_callers(count: usize) -> Repo {
    let repo = Repo::new("rendered-many", false);
    let callers: String = (0..count)
        .map(|i| format!("def caller_{i:03}():\n    return helper({i})\n\n\n"))
        .collect();
    repo.write("many.py", &format!("from app import helper\n\n\n{callers}"));
    repo.build();
    repo
}

#[test]
fn a_caller_row_shows_the_call_and_the_whole_answer_says_so() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::mcp_reply
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::Sources.line_naming
    let repo = Repo::new("rendered-callers", true);
    repo.build();
    let text = read(
        &repo,
        "query_graph_tool",
        json!({"pattern": "callers_of", "target": "app.py::helper"}),
    );
    assert!(text.contains("All 1 row(s):"), "{text}");
    assert!(
        text.contains("app.py\n  main:1-2\n    2: return helper()"),
        "{text}"
    );
    for noise in ["next:", "evidence_type", "_repo", "{"] {
        assert!(!text.contains(noise), "{noise}: {text}");
    }
}

#[test]
fn a_line_that_no_longer_names_the_target_is_only_a_number() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::Sources.line_naming
    let repo = Repo::new("rendered-stale", false);
    repo.build();
    repo.write(
        "app.py",
        "import os\n\n\ndef main():\n    return helper()\n",
    );
    let text = read(
        &repo,
        "query_graph_tool",
        json!({"pattern": "callers_of", "target": "app.py::helper"}),
    );
    assert!(text.contains("main:1-2 @2"), "{text}");
    assert!(!text.contains("    2: "), "{text}");
}

/// A callee's line is in the caller's file, so it is not read from the
/// callee's; the row shows the callee's declaration.
#[test]
fn a_callee_row_shows_its_declaration() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::Sources.declaration
    let repo = Repo::new("rendered-callees", false);
    repo.write(
        "lib.py",
        "import functools\n\n\n@functools.cache\ndef far():\n    pass\n",
    );
    repo.write(
        "use.py",
        "from lib import far\n\n\ndef near():\n    far()\n",
    );
    repo.build();
    let text = read(
        &repo,
        "query_graph_tool",
        json!({"pattern": "callees_of", "target": "use.py::near"}),
    );
    assert!(text.contains("lib.py\n  far:"), "{text}");
    assert!(text.contains("@5\n    def far():"), "{text}");
}

#[test]
fn a_minimal_answer_keeps_the_rows_its_json_cuts_and_fits_its_budget() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::render
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::mcp_arguments
    let repo = many_callers(60);
    let arguments =
        json!({"pattern": "callers_of", "target": "app.py::helper", "detail_level": "minimal"});
    let json_reply = call(&repo.context(), "query_graph_tool", &arguments).expect("json");
    assert_eq!(json_reply.value["results_complete"], false);
    let text = read(&repo, "query_graph_tool", arguments);
    assert!(text.contains("All 61 row(s):"), "{text}");
    assert!(text.contains("caller_059"), "{text}");
    assert!(text.chars().count() <= 8_000, "{}", text.chars().count());
}

/// Over the budget the source lines go before any row does.
#[test]
fn a_long_minimal_answer_drops_source_lines_not_rows() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::render
    let repo = many_callers(120);
    let ask = |level: &str| {
        read(
            &repo,
            "query_graph_tool",
            json!({"pattern": "callers_of", "target": "app.py::helper", "detail_level": level}),
        )
    };
    let (minimal, standard) = (ask("minimal"), ask("standard"));
    let rows = |text: &str| text.matches("  caller_").count();
    assert_eq!(rows(&minimal), rows(&standard), "{minimal}");
    assert!(standard.contains(": return helper("), "{standard}");
    assert!(
        minimal.chars().count() <= 8_000,
        "{}",
        minimal.chars().count()
    );
}

#[test]
fn a_cut_answer_counts_the_rest_and_names_the_next_page() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::reply_text
    let repo = many_callers(300);
    let text = read(
        &repo,
        "query_graph_tool",
        json!({"pattern": "callers_of", "target": "app.py::helper"}),
    );
    assert!(!text.contains("All "), "{text}");
    assert!(
        text.contains("files of all rows: app.py, many.py"),
        "{text}"
    );
    assert!(
        text.contains("next: query_graph_tool {\"offset\":"),
        "{text}"
    );
}

#[test]
fn an_empty_answer_names_the_gaps_a_found_one_leaves_out() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::reply_text
    let repo = Repo::new("rendered-empty", false);
    repo.build();
    let text = read(
        &repo,
        "semantic_search_nodes_tool",
        json!({"query": "zzz_no_such_symbol"}),
    );
    assert!(text.contains("gap: missing_embeddings"), "{text}");
    let text = read(
        &repo,
        "semantic_search_nodes_tool",
        json!({"query": "helper"}),
    );
    assert!(text.contains("def helper():"), "{text}");
    assert!(!text.contains("gap: missing_embeddings"), "{text}");
}

#[test]
fn an_ambiguous_name_is_answered_per_candidate() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::answer_text
    let repo = Repo::new("rendered-ambiguous", false);
    repo.write(
        "other.py",
        "def helper():\n    pass\n\n\ndef lone():\n    helper()\n",
    );
    repo.build();
    let text = read(
        &repo,
        "query_graph_tool",
        json!({"pattern": "callers_of", "target": "helper"}),
    );
    assert!(text.contains("## app.py::helper: 1 row(s), all"), "{text}");
    assert!(
        text.contains("## other.py::helper: 1 row(s), all"),
        "{text}"
    );
    assert!(text.contains("  lone:5-6\n    6: helper()"), "{text}");
}

#[test]
fn source_of_is_the_span_itself() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::source_text
    let repo = Repo::new("rendered-source", false);
    repo.build();
    let text = read(
        &repo,
        "query_graph_tool",
        json!({"pattern": "source_of", "target": "app.py::main"}),
    );
    assert!(
        text.contains("app.py::main:1-2\ndef main():\n    return helper()"),
        "{text}"
    );
}

#[test]
fn verbose_errors_and_other_tools_stay_json() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::mcp_reply
    let repo = Repo::new("rendered-json", false);
    repo.build();
    for (name, arguments) in [
        (
            "query_graph_tool",
            json!({"pattern": "callers_of", "target": "app.py::helper", "detail_level": "verbose"}),
        ),
        (
            "query_graph_tool",
            json!({"pattern": "callers_of", "target": "app.py::helper", "detail_level": "full"}),
        ),
        (
            "semantic_search_nodes_tool",
            json!({"query": "helper", "limit": 0}),
        ),
        ("list_graph_stats_tool", json!({})),
    ] {
        let context = repo.context();
        let Some(reply) = mcp_reply(&context, name, &arguments) else {
            assert!(
                call(&context, name, &arguments).is_none(),
                "{name} {arguments}"
            );
            continue;
        };
        let direct = call(&context, name, &arguments).expect("json");
        assert_eq!(reply.structured, Some(direct.value), "{name} {arguments}");
        assert_eq!(reply.text, direct.text, "{name} {arguments}");
    }
}

fn git(repo: &Repo, args: &[&str]) {
    let done = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(&repo.0)
        .output()
        .expect("git");
    assert!(done.status.success(), "{done:?}");
}

#[test]
fn a_review_shows_each_broken_reference_with_its_line() {
    // dagayn: tests crates/dagayn-tools/src/render/review.rs::problem
    let repo = Repo::new("rendered-dangling", true);
    repo.write(
        "user.py",
        "from app import helper\n\n\ndef use():\n    return helper()\n",
    );
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "--no-gpg-sign", "-m", "user"]);
    repo.write(
        "app.py",
        "def main():\n    return aid()\n\n\ndef aid():\n    pass\n",
    );
    git(&repo, &["commit", "-qa", "--no-gpg-sign", "-m", "rename"]);
    repo.build();
    let text = read(&repo, "review_tool", json!({"base": "HEAD~1"}));
    assert!(
        text.contains("dangling_reference: app.py:5 app.py::helper"),
        "{text}"
    );
    assert!(
        text.contains("  user.py:5 in user.py::use\n    return helper()"),
        "{text}"
    );
    for noise in ["\"action\"", "matched_by", "changed_functions", "next:"] {
        assert!(!text.contains(noise), "{noise}: {text}");
    }
}

#[test]
fn a_review_names_untested_functions_once_and_commands_once() {
    // dagayn: tests crates/dagayn-tools/src/render/review.rs::untested_file
    // dagayn: tests crates/dagayn-tools/src/render/review.rs::commands
    let repo = Repo::new("rendered-untested", true);
    let many: String = (0..14)
        .map(|i| format!("def lone_{i:02}():\n    pass\n\n\n"))
        .collect();
    repo.write("lone.py", &many);
    repo.write(
        "app.py",
        "def main():\n    return helper() + 1\n\n\ndef helper():\n    return 1\n",
    );
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "--no-gpg-sign", "-m", "edit"]);
    repo.build();
    let text = read(&repo, "review_tool", json!({"base": "HEAD~1"}));
    assert!(text.contains("  lone.py: lone_00, lone_01"), "{text}");
    assert!(text.contains("lone_09, +4 more"), "{text}");
    assert_eq!(text.matches("run: ").count(), 1, "{text}");
    assert!(text.contains("test_app.py"), "{text}");
}

/// A long review is cut at its level's budget and says so.
#[test]
fn a_long_review_fits_its_budget_and_counts_what_it_cut() {
    // dagayn: tests crates/dagayn-tools/src/render/review.rs::text
    let findings: Vec<Value> = (0..400)
        .map(|i| {
            json!({
                "kind": "untested_change",
                "file": format!("src/module_{i}.py"),
                "targets": [format!("src/module_{i}.py::a_function_name")],
                "function_count": 1,
            })
        })
        .collect();
    let reply = json!({"status": "ok", "summary": "s", "findings": findings});
    let arguments = json!({"detail_level": "minimal"});
    let text = dagayn_tools::render("review_tool", &arguments, &reply).expect("text");
    assert!(text.chars().count() <= 8_000, "{}", text.chars().count());
    assert!(text.contains("\ncut: "), "{text}");
    let whole = dagayn_tools::render("review_tool", &json!({}), &reply).expect("text");
    assert!(whole.contains("module_399"), "{whole}");
}

#[test]
fn a_verbose_review_stays_json() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::mcp_reply
    let repo = Repo::new("rendered-verbose-review", true);
    repo.build();
    let arguments = json!({"base": "HEAD", "detail_level": "verbose"});
    let context = Context {
        runtime: Some(json!({})),
        ..repo.context()
    };
    let reply = mcp_reply(&context, "review_tool", &arguments).expect("answer");
    assert!(reply.structured.is_some(), "{}", reply.text);
}

#[test]
fn a_ready_graph_is_one_line_and_a_partial_one_says_what_is_left() {
    // dagayn: tests crates/dagayn-tools/src/render/ensure.rs::text
    let render =
        |reply: Value| dagayn_tools::render("ensure_graph_tool", &json!({}), &reply).expect("text");
    let summary = "session prepare (incremental); sync=commit_synced; 9 nodes / 2 files; \
                   Incremental update: 1 files re-parsed. Changed: ['a.py'].";
    let ready = json!({
        "status": "ok", "summary": summary, "reason": "git_drift", "total_nodes": 9,
        "phases": {"structure": "done", "embedding": "done"},
        "build": {"changed_files": ["a.py"]}, "graph_health": {"reason_codes": []},
        "sync": {"unverified_file_count": 0},
    });
    assert_eq!(
        render(ready.clone()),
        "session prepare (incremental); sync=commit_synced; 9 nodes / 2 files; \
         Incremental update: 1 files re-parsed."
    );
    let mut partial = ready;
    partial["status"] = json!("partial");
    partial["phases"]["embedding"] = json!("pending");
    partial["embedding"] = json!({"summary": "added embed task 5"});
    partial["graph_health"]["reason_codes"] = json!(["missing_communities"]);
    partial["warnings"] = json!(["fts failed"]);
    let text = render(partial);
    for said in [
        "status: partial (git_drift)",
        "embedding: added embed task 5",
        "graph_health: missing_communities",
        "warnings: [\"fts failed\"]",
    ] {
        assert!(text.contains(said), "{said}: {text}");
    }
    let failed = json!({"status": "error", "summary": "x"});
    assert_eq!(
        dagayn_tools::render("ensure_graph_tool", &json!({}), &failed),
        None
    );
}

/// A rename lists every edit with its line, and the lines the graph does not
/// place: here a name inside a multi-line import, and a comment.
#[test]
fn a_rename_shows_its_edits_and_the_other_lines_with_the_name() {
    // dagayn: tests crates/dagayn-tools/src/render/refactor.rs::rename
    // dagayn: tests crates/dagayn-tools/src/refactor.rs::name_elsewhere
    let repo = Repo::new("rendered-rename", false);
    let calls: String = (0..25)
        .map(|i| format!("def user_{i}():\n    return shared_name()\n\n\n"))
        .collect();
    repo.write("lib.py", "def shared_name():\n    return 1\n");
    repo.write(
        "many.py",
        &format!("from lib import (\n    shared_name,\n)\n\n\n{calls}"),
    );
    repo.write("notes.py", "# shared_name is documented here\n");
    repo.build();
    let ask = |level: &str| {
        read(
            &repo,
            "refactor_tool",
            json!({"mode": "rename", "old_name": "shared_name", "new_name": "other_name",
                   "detail_level": level}),
        )
    };
    let text = ask("standard");
    assert!(ask("verbose").contains("other line(s) have the name"));
    assert!(!text.contains('{'), "{text}");
    assert!(text.contains("lib.py\n  1: def shared_name():"), "{text}");
    assert_eq!(text.matches(": return shared_name()").count(), 25, "{text}");
    let (_, elsewhere) = text.split_once("other line(s) have the name").expect(&text);
    assert!(
        elsewhere.contains("many.py\n  2: shared_name,"),
        "{elsewhere}"
    );
    assert!(
        elsewhere.contains("notes.py\n  1: # shared_name is documented here"),
        "{elsewhere}"
    );
}

#[test]
fn dead_code_shows_declarations_and_how_far_the_name_was_searched() {
    // dagayn: tests crates/dagayn-tools/src/render/refactor.rs::dead_code
    let repo = Repo::new("rendered-dead", false);
    repo.write("unused.py", "def _nobody_calls():\n    return 1\n");
    repo.build();
    let text = read(&repo, "refactor_tool", json!({"mode": "dead_code"}));
    assert!(
        text.contains("unused.py\n  _nobody_calls:1\n    def _nobody_calls():"),
        "{text}"
    );
    assert!(
        text.contains("Each name appears nowhere else in the "),
        "{text}"
    );
    for noise in ["caller_count", "no_callers", "_repo", "{"] {
        assert!(!text.contains(noise), "{noise}: {text}");
    }
    let suggest = read(&repo, "refactor_tool", json!({}));
    assert!(suggest.contains("unused.py:1 _nobody_calls"), "{suggest}");
}

/// Leaving a symbol out silently sends the reader to look for it: a property
/// nothing names is listed as left out, and the rest is accounted for.
#[test]
fn dead_code_accounts_for_every_other_symbol_in_scope() {
    // dagayn: tests crates/dagayn-tools/src/render/refactor.rs::unnamed
    // dagayn: tests crates/dagayn-tools/src/dead_code_verify.rs::named_only_at_definition
    let repo = Repo::new("rendered-unnamed", false);
    repo.write(
        "box.py",
        "class Box:\n    @property\n    def width_only_here(self):\n        return 1\n\n\n\
         def used():\n    return Box()\n\n\ndef _orphan():\n    return used()\n",
    );
    repo.write(
        "test_box.py",
        "def test_nothing_names_this():\n    assert True\n",
    );
    repo.build();
    let text = read(&repo, "refactor_tool", json!({"mode": "dead_code"}));
    let (dead, rest) = text
        .split_once("left out though their name appears nowhere else")
        .expect(&text);
    assert!(dead.contains("  _orphan:"), "{text}");
    assert!(!dead.contains("width_only_here"), "{text}");
    assert!(rest.contains("box.py::Box.width_only_here:"), "{text}");
    assert!(rest.contains("@property"), "{text}");
    assert!(rest.contains("Every other function and class"), "{text}");
    for name in ["used:", "Box:", "test_nothing"] {
        assert!(!rest.contains(name), "{name}: {text}");
    }
}

#[test]
fn an_import_cycle_is_a_path_with_the_import_of_each_hop() {
    // dagayn: tests crates/dagayn-tools/src/render/architecture.rs::cycle_lines
    let repo = Repo::new("rendered-cycle", false);
    repo.write("left.py", "import right\n\n\ndef l():\n    right.r()\n");
    repo.write("right.py", "import left\n\n\ndef r():\n    left.l()\n");
    repo.build();
    let ask = |level: &str| {
        read(
            &repo,
            "architecture_analysis_tool",
            json!({"mode": "import_cycles", "scope_kind": "file", "detail_level": level}),
        )
    };
    let (minimal, standard) = (ask("minimal"), ask("standard"));
    assert!(
        minimal.contains("left.py -> right.py -> left.py"),
        "{minimal}"
    );
    assert!(
        standard.contains("  left.py:1 imports right.py: import right"),
        "{standard}"
    );
}

/// core <- api, cli; api <-> util; so api -> util rises and is marked, and a
/// test's import counts for nothing.
#[test]
fn stability_lists_every_scope_and_marks_what_rises() {
    // dagayn: tests crates/dagayn-tools/src/stability_map.rs::stability
    // dagayn: tests crates/dagayn-tools/src/render/architecture.rs::stability
    // dagayn: tests crates/dagayn-tools/src/cycles.rs::import_hops
    let repo = Repo::new("rendered-stability", false);
    repo.write(
        "core/base.py",
        "from abc import ABC\n\n\nclass Port(ABC):\n    pass\n\n\nclass Impl:\n    pass\n",
    );
    repo.write(
        "core/late.py",
        "def load():\n    from util.text import trim\n\n    return trim\n",
    );
    repo.write(
        "util/text.py",
        "from api.web import serve\n\n\ndef trim():\n    return serve\n",
    );
    repo.write(
        "api/web.py",
        "from core.base import Port\n\n\ndef serve():\n    return Port\n",
    );
    repo.write(
        "cli/main.py",
        "from core.base import Impl\n\n\ndef main():\n    return Impl\n",
    );
    repo.write(
        "tests/test_web.py",
        "from api.web import serve\n\n\ndef test_it():\n    serve()\n",
    );
    repo.build();
    let ask = |level: &str| json!({"mode": "stability", "scope_kind": "directory", "detail_level": level});
    let text = read(&repo, "architecture_analysis_tool", ask("minimal"));
    for line in [
        "  api: 1 1 0.50",
        "  cli: 0 1 1.00",
        "  core: 2 1 0.33 | 0.50 0.17 (1/2)",
        "  util: 1 1 0.50",
        "  core (0.33) -> util (0.50): 1 import(s), core/late.py:2: from util.text import trim",
        "  api -> core",
        "  cli -> core",
        "  util -> api",
    ] {
        assert!(text.contains(&format!("\n{line}")), "{line}: {text}");
    }
    assert!(!text.contains("tests:"), "{text}");
    let raw = answer(
        &Context {
            runtime: Some(json!({})),
            ..repo.context()
        },
        "architecture_analysis_tool",
        ask("verbose"),
    );
    assert_eq!(raw["violation_count"], 1, "{raw}");
    // `core/` keeps `core` itself; with nothing else in scope it has no
    // dependency left.
    let mut only = ask("minimal");
    if let Some(map) = only.as_object_mut() {
        map.remove("detail_level");
    }
    only["unit_filter"] = json!(["core/", "util/"]);
    let text = read(&repo, "architecture_analysis_tool", only);
    assert!(text.contains("\n  core: 0 1 1.00"), "{text}");
    assert!(!text.contains("\n  api:"), "{text}");
    assert_eq!(raw["results_complete"], true, "{raw}");
}

/// The JSON of a hundred dependencies passes `minimal`'s budget; the text has
/// each, and every scope they name.
#[test]
fn stability_keeps_what_the_minimal_json_cuts() {
    // dagayn: tests crates/dagayn-tools/src/render/mod.rs::mcp_arguments
    let repo = Repo::new("rendered-stability-many", false);
    repo.write("base/core.py", "def core():\n    return 1\n");
    for i in 0..100 {
        repo.write(
            &format!("part{i:03}/use.py"),
            "from base.core import core\n\n\ndef use():\n    return core()\n",
        );
    }
    repo.build();
    let text = read(
        &repo,
        "architecture_analysis_tool",
        json!({"mode": "stability", "scope_kind": "directory"}),
    );
    assert!(text.contains("\n  base: 100 0 0.00"), "{text}");
    assert_eq!(text.matches(": 0 1 1.00").count(), 100, "{text}");
    assert!(text.contains("This is every dependency"), "{text}");
}

#[test]
fn an_overview_lists_units_and_dependencies_a_line_each() {
    // dagayn: tests crates/dagayn-tools/src/render/architecture.rs::unit
    // dagayn: tests crates/dagayn-tools/src/render/architecture.rs::edge
    let repo = Repo::new("rendered-overview", false);
    for (name, dependency) in [("low", ""), ("high", "low = { path = \"../low\" }\n")] {
        repo.write(
            &format!("crates/{name}/Cargo.toml"),
            &format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n\n[dependencies]\n{dependency}"
            ),
        );
    }
    repo.write("crates/low/src/lib.rs", "pub fn base() {}\n");
    repo.write(
        "crates/high/src/lib.rs",
        "use low::base;\n\npub fn top() {\n    base();\n}\n",
    );
    repo.build();
    let text = read(&repo, "architecture_analysis_tool", json!({}));
    assert!(
        text.contains("  low (cargo_crate, crates/low): 1, "),
        "{text}"
    );
    assert!(text.contains("  high -> low: declared"), "{text}");
}

#[test]
fn a_flow_shows_each_call_of_a_path_and_the_chain_to_a_target() {
    // dagayn: tests crates/dagayn-tools/src/render/flow.rs::path_lines
    // dagayn: tests crates/dagayn-tools/src/render/flow.rs::steps
    let repo = Repo::new("rendered-flow", false);
    repo.write("low.py", "def bottom():\n    return 1\n");
    repo.write(
        "mid.py",
        "from low import bottom\n\n\ndef inner():\n    return bottom()\n\n\ndef middle():\n    return inner()\n",
    );
    repo.write(
        "top.py",
        "from mid import middle\n\n\ndef main():\n    middle()\n\n\nif __name__ == \"__main__\":\n    main()\n",
    );
    repo.build();
    let path = read(
        &repo,
        "flow_tool",
        json!({"mode": "path", "symbols": ["top.py::main", "low.py::bottom"]}),
    );
    assert!(
        path.contains("top.py::main\n  -> mid.py::middle called at top.py:5: middle()"),
        "{path}"
    );
    assert!(path.contains("no shorter chain"), "{path}");
    let reach = read(&repo, "flow_tool", json!({"target": "low.py::bottom"}));
    assert!(
        reach.contains("  -> mid.py::middle -> inner -> low.py::bottom"),
        "{reach}"
    );
    let units = read(&repo, "flow_tool", json!({}));
    assert!(units.contains("  top.py\n    main:4 (main)"), "{units}");
    for text in [path, reach, units] {
        assert!(!text.contains('{'), "{text}");
    }
}
