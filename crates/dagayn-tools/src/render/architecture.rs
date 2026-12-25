//! `architecture_analysis_tool`: findings, units, and dependencies a line
//! each; an import cycle as the path that closes it.

use serde_json::{Value, json};

use super::{Sources, gaps, is_empty, list, module_name, refactor, strings, unsaid};

/// Reply fields the text says another way, or that restate the request.
const SAID: [&str; 22] = [
    "_repo",
    "_truncation",
    "artifact_scope",
    "cycle_count",
    "cycles",
    "dependencies",
    "findings",
    "findings_omitted",
    "groups",
    "missingness",
    "mode",
    "next",
    "results_complete",
    "scope_kind",
    "scopes",
    "status",
    "summary",
    "truncated",
    "unit_edges",
    "unit_filter",
    "units",
    "violation_count",
];

const UNIT_SAID: [&str; 6] = ["files", "kind", "name", "path", "symbols", "tests"];
const EDGE_COUNTS: [&str; 4] = ["imports", "calls", "references", "bridges"];

pub(super) fn text(reply: &Value, mut sources: Option<&mut Sources>) -> String {
    let mut out = vec![reply["summary"].as_str().unwrap_or("").to_string()];
    for cycle in list(reply, "cycles") {
        cycle_lines(cycle, sources.as_deref_mut(), &mut out);
    }
    stability(reply, sources, &mut out);
    refactor::findings(reply, &mut out);
    let units = list(reply, "units");
    if !units.is_empty() {
        out.push("units (files, symbols, tests):".into());
        out.extend(units.iter().map(unit));
    }
    let edges = list(reply, "unit_edges");
    if !edges.is_empty() {
        out.push("dependencies:".into());
        out.extend(edges.iter().map(edge));
    }
    unsaid(reply, &SAID, &mut out);
    gaps(reply, false, &mut out);
    out.retain(|line| !line.is_empty());
    out.join("\n")
}

/// Each scope's numbers, then the dependencies: those against the Stable
/// Dependencies Principle with the import that makes them, the rest by source.
fn stability(reply: &Value, mut sources: Option<&mut Sources>, out: &mut Vec<String>) {
    let scopes = list(reply, "scopes");
    if scopes.is_empty() {
        return;
    }
    let number = |value: &Value| format!("{:.2}", value.as_f64().unwrap_or(0.0));
    let mut instability = std::collections::HashMap::new();
    out.push("scope: Ca Ce I | A D (abstract/all types)".into());
    for scope in scopes {
        let name = scope["scope"].as_str().unwrap_or("");
        let i = number(&scope["instability"]);
        let mut line = format!("  {name}: {} {} {i}", scope["ca"], scope["ce"]);
        if !is_empty(&scope["types"]) {
            line.push_str(&format!(
                " | {} {} ({}/{})",
                number(&scope["abstractness"]),
                number(&scope["distance"]),
                scope["abstract_types"],
                scope["types"]
            ));
        }
        out.push(line);
        instability.insert(name, i);
    }
    let (against, along): (Vec<&Value>, Vec<&Value>) = list(reply, "dependencies")
        .iter()
        .partition(|edge| edge["violates_sdp"] == json!(true));
    if !against.is_empty() {
        out.push("against SDP (I rises), with one import of each:".into());
    }
    for edge in against {
        let text = |key: &str| edge[key].as_str().unwrap_or("");
        let i = |key: &str| instability.get(text(key)).map_or("?", String::as_str);
        let mut line = format!(
            "  {} ({}) -> {} ({}): {} import(s), {}:{}",
            text("from"),
            i("from"),
            text("to"),
            i("to"),
            edge["imports"],
            text("file"),
            edge["line"]
        );
        if let (Some(sources), Some(at)) = (sources.as_deref_mut(), edge["line"].as_i64())
            && let Some(source) =
                sources.line_naming(text("file"), at, module_name(text("imported")))
        {
            line.push_str(&format!(": {source}"));
        }
        out.push(line);
    }
    let mut rows: Vec<(&str, Vec<&str>)> = Vec::new();
    for edge in along {
        let (from, to) = (
            edge["from"].as_str().unwrap_or(""),
            edge["to"].as_str().unwrap_or(""),
        );
        match rows.iter_mut().find(|(seen, _)| *seen == from) {
            Some((_, targets)) => targets.push(to),
            None => rows.push((from, vec![to])),
        }
    }
    if !rows.is_empty() {
        out.push("other dependencies:".into());
        out.extend(
            rows.iter()
                .map(|(from, to)| format!("  {from} -> {}", to.join(", "))),
        );
    }
}

/// `a -> b -> a`, then the import to look at for each hop where the reply
/// has them.
fn cycle_lines(cycle: &Value, mut sources: Option<&mut Sources>, out: &mut Vec<String>) {
    let scopes = if cycle.is_array() {
        strings(cycle)
    } else {
        strings(&cycle["scopes"])
    };
    out.push(
        scopes
            .iter()
            .chain(scopes.first())
            .copied()
            .collect::<Vec<_>>()
            .join(" -> "),
    );
    for import in list(cycle, "imports") {
        let (from, to) = (
            import["from"].as_str().unwrap_or(""),
            import["to"].as_str().unwrap_or(""),
        );
        let mut line = format!("  {from}:{} imports {to}", import["line"]);
        if let Some(count) = import["imports"].as_u64().filter(|count| *count > 1) {
            line.push_str(&format!(" (1 of {count})"));
        }
        if let (Some(sources), Some(number)) = (sources.as_deref_mut(), import["line"].as_i64())
            && let Some(source) = sources.line_naming(from, number, module_name(to))
        {
            line.push_str(&format!(": {source}"));
        }
        out.push(line);
    }
}

fn unit(unit: &Value) -> String {
    let mut line = format!(
        "  {} ({}, {}): {}, {}, {}",
        unit["name"].as_str().unwrap_or(""),
        unit["kind"].as_str().unwrap_or(""),
        unit["path"]
            .as_str()
            .filter(|p| !p.is_empty())
            .unwrap_or("."),
        unit["files"],
        unit["symbols"],
        unit["tests"]
    );
    if let Some(fields) = unit.as_object() {
        for (key, value) in fields {
            if !UNIT_SAID.contains(&key.as_str()) && !is_empty(value) {
                line.push_str(&format!(" {key}={value}"));
            }
        }
    }
    line
}

/// `a -> b: declared, 2 imports, 5 calls`.
fn edge(edge: &Value) -> String {
    let mut facts = Vec::new();
    if edge["declared"] == json!(true) {
        facts.push("declared".to_string());
    }
    facts.extend(EDGE_COUNTS.iter().filter_map(|key| {
        let count = edge[*key].as_u64().filter(|count| *count > 0)?;
        Some(format!("{count} {key}"))
    }));
    if let Some(fields) = edge.as_object() {
        facts.extend(
            fields
                .iter()
                .filter(|(key, value)| {
                    !EDGE_COUNTS.contains(&key.as_str())
                        && !matches!(key.as_str(), "declared" | "from" | "to")
                        && !is_empty(value)
                })
                .map(|(key, value)| format!("{key}={value}")),
        );
    }
    format!(
        "  {} -> {}: {}",
        edge["from"].as_str().unwrap_or(""),
        edge["to"].as_str().unwrap_or(""),
        facts.join(", ")
    )
}
