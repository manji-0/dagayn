//! `ensure_graph_tool`: one line when the graph is ready, and what is wrong
//! when it is not.

use serde_json::{Value, json};

use super::{ROUTINE_GAPS, list, strings, unsaid};

/// Reply fields the text says another way, or that change no decision. The
/// rest (`warnings`, `errors`, `skipped`) are printed.
const SAID: [&str; 20] = [
    "_repo",
    "action",
    "budget_seconds",
    "build",
    "elapsed_seconds",
    "embedding",
    "embedding_policy",
    "files_count",
    "graph_health",
    "last_updated",
    "local_embedding",
    "phases",
    "reason",
    "repo_root",
    "status",
    "summary",
    "sync",
    "total_edges",
    "total_nodes",
    "worktree_seed",
];

pub(super) fn text(reply: &Value, status: &str) -> String {
    let mut out = Vec::new();
    // The files an update read are the working tree's to list.
    let summary = reply["summary"].as_str().unwrap_or("");
    out.push(summary.split(" Changed: ").next().unwrap_or("").to_string());
    if status != "ok" {
        out.push(format!(
            "status: {status} ({})",
            reply["reason"].as_str().unwrap_or("")
        ));
    }
    let sync = &reply["sync"];
    if let Some(count) = sync["unverified_file_count"].as_u64().filter(|n| *n > 0) {
        out.push(format!("{count} file(s) not checked against the graph"));
    }
    let codes: Vec<&str> = strings(&reply["graph_health"]["reason_codes"])
        .into_iter()
        .filter(|code| !ROUTINE_GAPS.contains(code))
        .collect();
    if !codes.is_empty() {
        out.push(format!("graph_health: {}", codes.join(", ")));
    }
    let embedding = &reply["embedding"];
    if reply["phases"]["embedding"] != json!("done")
        && let Some(note) = embedding["error"]
            .as_str()
            .or_else(|| embedding["summary"].as_str())
    {
        out.push(format!("embedding: {note}"));
    }
    if reply["worktree_seed"]["seeded"] == json!(true) {
        out.push(format!("worktree_seed: {}", reply["worktree_seed"]));
    }
    // A build that failed says so at the top level; its own warnings may not.
    if reply.get("warnings").is_none() {
        out.extend(
            list(&reply["build"], "warnings")
                .iter()
                .map(|warning| format!("warning: {warning}")),
        );
    }
    unsaid(reply, &SAID, &mut out);
    out.join("\n")
}
