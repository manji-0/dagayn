//! The text an MCP client reads for a query or a search.

use dagayn_tools::{Reply, call, mcp_reply};
use serde_json::{Value, json};

use crate::common::Repo;

fn read(repo: &Repo, name: &str, arguments: Value) -> String {
    let Reply { text, structured } = mcp_reply(&repo.context(), name, &arguments).expect("answer");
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
    // dagayn: tests crates/dagayn-tools/src/render.rs::mcp_reply
    // dagayn: tests crates/dagayn-tools/src/render.rs::Sources.line_naming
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
    // dagayn: tests crates/dagayn-tools/src/render.rs::Sources.line_naming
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
    // dagayn: tests crates/dagayn-tools/src/render.rs::Sources.declaration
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
    // dagayn: tests crates/dagayn-tools/src/render.rs::render
    // dagayn: tests crates/dagayn-tools/src/render.rs::mcp_arguments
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
    // dagayn: tests crates/dagayn-tools/src/render.rs::render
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
    // dagayn: tests crates/dagayn-tools/src/render.rs::reply_text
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
    // dagayn: tests crates/dagayn-tools/src/render.rs::reply_text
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
    // dagayn: tests crates/dagayn-tools/src/render.rs::answer_text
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
    // dagayn: tests crates/dagayn-tools/src/render.rs::source_text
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
    // dagayn: tests crates/dagayn-tools/src/render.rs::mcp_reply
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
