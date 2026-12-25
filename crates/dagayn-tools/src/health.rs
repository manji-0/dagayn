//! What `dagayn report` draws: the scopes, dependencies, and cycles of
//! `architecture_analysis_tool`, whole, and each scope's functions with
//! whether a test reaches them.

use std::collections::HashSet;
use std::path::Path;

use dagayn_graph::GraphStore;
use serde_json::{Value, json};

use crate::architecture::{Artifact, Snapshot};
use crate::cycles::{CycleRequest, cyclic_groups, import_hops};
use crate::findings::{is_production_code, reached_by_test};

pub(crate) fn health(
    store: &GraphStore,
    root: &Path,
    scope_kind: &str,
    prefixes: Option<&[String]>,
    with_reach: bool,
) -> Option<Value> {
    let request = CycleRequest {
        scope_kind,
        unit_filter: prefixes,
        import_kind: None,
        artifact: Artifact::Code,
        artifact_scope: "code",
        detail_level: "standard",
        root,
    };
    let snapshot = Snapshot::read(store)?;
    let view = request.view(&snapshot);
    let hops = import_hops(&request, &snapshot, &view);
    let (_, groups) = cyclic_groups(&hops);
    let measured = crate::stability_map::measure(&request, &snapshot, &view, &hops);
    let scopes: HashSet<&str> = measured
        .scopes
        .iter()
        .filter_map(|row| row["scope"].as_str())
        .collect();
    let mut functions = Vec::new();
    for node in &snapshot.all_nodes {
        let file = Path::new(&node.file_path);
        let relative = file.strip_prefix(root).unwrap_or(file).to_string_lossy();
        if node.kind != "Function" || !is_production_code(node, &relative) {
            continue;
        }
        let scope = view.scope_of(&node.file_path);
        if !scopes.contains(scope.as_str()) {
            continue;
        }
        let mut row = json!({
            "scope": scope,
            "file": relative,
            "line_start": node.line_start,
            "line_end": node.line_end,
        });
        if with_reach {
            row["tested"] = json!(reached_by_test(store, root, node)?);
        }
        functions.push(row);
    }
    Some(json!({
        "scopes": measured.scopes,
        "dependencies": measured.dependencies,
        "violation_count": measured.violations,
        "groups": groups,
        "functions": functions,
    }))
}
