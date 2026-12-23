use dagayn_tools::Context;
use serde_json::json;

use crate::common::{Repo, answer, declines};

#[test]
fn flow_tool_answers_entry_points_and_declines_stored_flow_modes() {
    // dagayn: tests crates/dagayn-tools/src/flow.rs::flow
    let repo = Repo::new("flows", true);
    repo.build();
    let context = Context {
        runtime: Some(json!({})),
        ..repo.context()
    };
    let map = answer(&context, "flow_tool", json!({}));
    assert_eq!(map["status"], "ok");
    assert!(map.get("called_subtool").is_none());
    assert!(map.get("flows").is_none());
    assert_eq!(
        answer(&context, "flow_tool", json!({"mode": "entry_points"})),
        map
    );
    for arguments in [
        json!({"mode": "list"}),
        json!({"mode": "get", "flow_id": 1}),
        json!({"sort_by": "criticality"}),
        json!({"flow_name": "main"}),
    ] {
        assert!(
            declines(&context, "flow_tool", arguments.clone()),
            "{arguments}"
        );
    }
}

#[test]
fn flow_tool_finds_the_entry_points_that_reach_a_target() {
    // dagayn: tests crates/dagayn-tools/src/flow.rs::flow
    let repo = Repo::new("entry", true);
    repo.build();
    let context = Context {
        runtime: Some(json!({})),
        ..repo.context()
    };
    let found = answer(
        &context,
        "flow_tool",
        json!({"mode": "entry_points", "target": "helper"}),
    );
    assert!(found.get("called_subtool").is_none());
    assert_eq!(found["target"], "app.py::helper");
    // `test_main` also calls main, through test code that is not walked.
    assert_eq!(
        found["entry_points"],
        json!([{
            "entry_point": "app.py::main",
            "kind": "main",
            "hops": 1,
            "chain": ["app.py::main", "app.py::helper"],
            "file": "app.py",
            "line": 1,
        }])
    );
    assert_eq!(found["entry_points_omitted"], 0);

    let minimal = answer(
        &context,
        "flow_tool",
        json!({"mode": "entry_points", "target": "app.py::helper", "detail_level": "minimal"}),
    );
    assert!(minimal["entry_points"][0].get("file").is_none());

    let missing = answer(
        &context,
        "flow_tool",
        json!({"mode": "entry_points", "target": "nowhere"}),
    );
    assert_eq!(missing["status"], "not_found");
    // Without a target: the repository's entry points per unit.
    let listed = answer(&context, "flow_tool", json!({"mode": "entry_points"}));
    assert_eq!(listed["entry_point_count"], 1);
    assert_eq!(listed["kinds"], json!({"main": 1}));
    assert_eq!(
        listed["units"][0]["entry_points"][0]["entry_point"],
        "app.py::main"
    );
    assert_eq!(listed["units"][0]["entry_points_omitted"], 0);
}

#[test]
fn flow_tool_walks_past_called_handlers_and_skips_test_only_code() {
    // dagayn: tests crates/dagayn-tools/src/flow.rs::flow
    // A `handle_*` helper that production code calls is a step, not the
    // way in; a function only its test calls is not a way in either.
    let repo = Repo::new("entry-handlers", true);
    repo.write(
        "worker.py",
        "def scheduled():\n    return handle_inbox_follow()\n\n\n\
         def handle_inbox_follow():\n    return make_id()\n\n\n\
         def make_id():\n    return 1\n\n\n\
         def lists_page():\n    return make_id()\n",
    );
    repo.write(
        "test_worker.py",
        "from worker import lists_page\n\n\ndef test_lists_page():\n    lists_page()\n",
    );
    repo.build();
    let context = Context {
        runtime: Some(json!({})),
        ..repo.context()
    };
    let found = answer(
        &context,
        "flow_tool",
        json!({"mode": "entry_points", "target": "worker.py::make_id"}),
    );
    let entries: Vec<(&str, &str)> = found["entry_points"]
        .as_array()
        .expect("entry points")
        .iter()
        .map(|e| {
            (
                e["entry_point"].as_str().unwrap_or_default(),
                e["kind"].as_str().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        entries,
        vec![("worker.py::scheduled", "uncalled")],
        "{found}"
    );
    assert_eq!(
        found["entry_points"][0]["chain"],
        json!([
            "worker.py::scheduled",
            "worker.py::handle_inbox_follow",
            "worker.py::make_id"
        ])
    );
}

/// The answer to `mode="path"` on a repository holding `files`.
fn path_answer(label: &str, files: &[(&str, &str)], symbols: &[&str]) -> serde_json::Value {
    let repo = Repo::new(label, true);
    for (path, content) in files {
        repo.write(path, content);
    }
    repo.build();
    let context = Context {
        runtime: Some(json!({})),
        ..repo.context()
    };
    answer(
        &context,
        "flow_tool",
        json!({"mode": "path", "symbols": symbols}),
    )
}

/// `(kind, site, candidate)` of each possible link.
fn links(map: &serde_json::Value) -> Vec<(&str, &str, &str)> {
    let text = |link: &'_ serde_json::Value, key: &str| -> String {
        link[key].as_str().unwrap_or_default().to_string()
    };
    map["possible_links"]
        .as_array()
        .expect("possible links")
        .iter()
        .map(|link| {
            assert!(!text(link, "claim").is_empty());
            (
                link["kind"].as_str().unwrap_or_default(),
                link["site"].as_str().unwrap_or_default(),
                link["candidate"].as_str().unwrap_or_default(),
            )
        })
        .collect()
}

const CHAIN: &str = "def start():\n    return middle()\n\n\n\
    def middle():\n    return step()\n\n\n\
    def step():\n    return finish()\n\n\n\
    def finish():\n    return 1\n";

#[test]
fn flow_paths_connect_symbols_named_in_any_order() {
    // dagayn: tests crates/dagayn-tools/src/flow_path.rs::paths
    let found = path_answer("path", &[("flow.py", CHAIN)], &["finish", "start"]);
    assert_eq!(found["connected"], true, "{found:?}");
    assert_eq!(
        found["paths"],
        json!([{
            "from": "flow.py::start",
            "to": "flow.py::finish",
            "hops": 3,
            "chain": ["flow.py::start", "flow.py::middle", "flow.py::step", "flow.py::finish"],
            "calls": [
                {"file": "flow.py", "line": 2, "confidence_tier": "EXTRACTED"},
                {"file": "flow.py", "line": 6, "confidence_tier": "EXTRACTED"},
                {"file": "flow.py", "line": 10, "confidence_tier": "EXTRACTED"},
            ],
        }])
    );
    assert!(found.get("possible_links").is_none());
    // The steps nobody named are what is left to read.
    assert_eq!(found["next"][0]["args"]["target"], "flow.py::middle");
}

#[test]
fn a_flow_path_stops_at_the_next_named_symbol() {
    // dagayn: tests crates/dagayn-tools/src/flow_path.rs::paths
    let found = path_answer(
        "path-stops",
        &[("flow.py", CHAIN)],
        &["start", "step", "finish"],
    );
    let ends: Vec<(&str, &str)> = found["paths"]
        .as_array()
        .expect("paths")
        .iter()
        .map(|p| (p["from"].as_str().unwrap(), p["to"].as_str().unwrap()))
        .collect();
    assert_eq!(
        ends,
        [
            ("flow.py::start", "flow.py::step"),
            ("flow.py::step", "flow.py::finish")
        ]
    );
}

#[test]
fn a_broken_flow_path_names_the_call_of_unknown_receiver() {
    // dagayn: tests crates/dagayn-tools/src/flow_path.rs::paths
    let found = path_answer(
        "path-receiver",
        &[
            (
                "run.py",
                "def run(job):\n    prepare(job)\n\n\ndef prepare(job):\n    job.execute()\n",
            ),
            (
                "jobs.py",
                "class Mail:\n    def execute(self):\n        send()\n\n\ndef send():\n    pass\n",
            ),
        ],
        &["run", "send"],
    );
    assert_eq!(found["connected"], false, "{found:?}");
    assert_eq!(found["paths"], json!([]));
    assert_eq!(found["groups"], json!([["run.py::run"], ["jobs.py::send"]]));
    assert_eq!(
        links(&found),
        [(
            "unresolved_call",
            "run.py::prepare",
            "jobs.py::Mail.execute"
        )]
    );
    let link = &found["possible_links"][0];
    assert_eq!(link["line"], 6);
    assert_eq!(
        link["chain_to_site"],
        json!(["run.py::run", "run.py::prepare"])
    );
    assert_eq!(
        link["chain_from_candidate"],
        json!(["jobs.py::Mail.execute", "jobs.py::send"])
    );
    assert_eq!(found["next"][0]["args"]["target"], "run.py::prepare");
}

#[test]
fn a_broken_flow_path_names_the_override_of_a_called_method() {
    // dagayn: tests crates/dagayn-tools/src/flow_path.rs::paths
    let found = path_answer(
        "path-override",
        &[(
            "store.py",
            "class Store:\n    def save(self):\n        raise NotImplementedError\n\n\n\
             class DiskStore(Store):\n    def save(self):\n        write_disk()\n\n\n\
             class Unrelated:\n    def save(self):\n        write_disk()\n\n\n\
             def write_disk():\n    pass\n\n\n\
             def persist(store: Store):\n    store.save()\n",
        )],
        &["persist", "write_disk"],
    );
    assert_eq!(
        links(&found),
        [("override", "store.py::persist", "store.py::DiskStore.save")],
        "{found:?}"
    );
}

#[test]
fn a_broken_flow_path_names_where_a_callback_is_handed_over() {
    // dagayn: tests crates/dagayn-tools/src/flow_path.rs::paths
    let found = path_answer(
        "path-value",
        &[(
            "bus.py",
            "def on_save():\n    notify()\n\n\ndef notify():\n    pass\n\n\n\
             HANDLERS = {\"save\": on_save}\n\n\n\
             def dispatch(name):\n    HANDLERS[name]()\n",
        )],
        &["dispatch", "notify"],
    );
    let found_links = links(&found);
    assert_eq!(found_links.len(), 1, "{found:?}");
    assert_eq!(found_links[0].0, "value_use");
    assert_eq!(found_links[0].2, "bus.py::on_save");
    assert_eq!(found["possible_links"][0]["line"], 9);
}

#[test]
fn flow_paths_report_symbols_nothing_links() {
    // dagayn: tests crates/dagayn-tools/src/flow_path.rs::paths
    let found = path_answer(
        "path-none",
        &[("a.py", "def one():\n    pass\n\n\ndef two():\n    pass\n")],
        &["one", "two"],
    );
    assert_eq!(found["connected"], false);
    assert_eq!(found["possible_links"], json!([]));
    assert_eq!(found["next"], json!([]));
    assert!(
        found["missingness"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["reason_code"] == "static_calls_only")
    );
}

#[test]
fn flow_paths_ask_for_a_unique_symbol_and_decline_mixed_arguments() {
    // dagayn: tests crates/dagayn-tools/src/flow_path.rs::paths
    // dagayn: tests crates/dagayn-tools/src/flow.rs::flow
    let repo = Repo::new("path-names", true);
    repo.write("one.py", "def twin():\n    pass\n");
    repo.write("two.py", "def twin():\n    pass\n");
    repo.build();
    let context = Context {
        runtime: Some(json!({})),
        ..repo.context()
    };
    let ask = |symbols| {
        answer(
            &context,
            "flow_tool",
            json!({"mode": "path", "symbols": symbols}),
        )
    };
    let ambiguous = ask(json!(["main", "twin"]));
    assert_eq!(ambiguous["status"], "ambiguous");
    assert_eq!(ambiguous["symbol"], "twin");
    assert_eq!(
        ambiguous["next"][0]["args"],
        json!({"mode": "path", "symbols": ["main", "one.py::twin"]})
    );
    let missing = ask(json!(["main", "nowhere"]));
    assert_eq!(missing["status"], "not_found");
    assert_eq!(missing["symbol"], "nowhere");
    for arguments in [
        json!({"mode": "path"}),
        json!({"mode": "path", "symbols": ["main"]}),
        json!({"mode": "path", "symbols": ["main", "helper"], "target": "main"}),
        json!({"mode": "entry_points", "symbols": ["main", "helper"]}),
    ] {
        assert!(
            declines(&context, "flow_tool", arguments.clone()),
            "{arguments}"
        );
    }
}
