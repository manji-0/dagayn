//! `flow_tool`: each entry point with the chain that reaches the target,
//! and each path as its calls, one line per hop with the calling line.

use serde_json::{Value, json};

use super::{Sources, gaps, is_empty, last_name, list, strings, unsaid};

/// Reply fields the text says another way, or that restate the request.
const SAID: [&str; 20] = [
    "_repo",
    "candidates",
    "connected",
    "entry_point_count",
    "entry_points",
    "entry_points_omitted",
    "groups",
    "kinds",
    "missingness",
    "mode",
    "next",
    "paths",
    "possible_links",
    "possible_links_omitted",
    "reached_callers",
    "status",
    "summary",
    "symbol",
    "target",
    "units",
];

pub(super) fn text(reply: &Value, mut sources: Option<&mut Sources>) -> String {
    let mut out = vec![reply["summary"].as_str().unwrap_or("").to_string()];
    let paths = list(reply, "paths");
    for path in paths {
        path_lines(path, sources.as_deref_mut(), &mut out);
    }
    if !paths.is_empty() && reply["truncated"] != json!(true) {
        out.push("The graph has no shorter chain of calls between them.".into());
    }
    links(reply, sources, &mut out);
    let entries = list(reply, "entry_points");
    for entry in entries {
        out.push(format!(
            "{}:{} ({})",
            entry["entry_point"].as_str().unwrap_or(""),
            entry["line"],
            entry["kind"].as_str().unwrap_or("")
        ));
        let chain = strings(&entry["chain"]);
        if chain.len() > 1 {
            out.push(format!("  -> {}", steps(&chain)));
        }
    }
    let omitted = reply["entry_points_omitted"].as_u64().unwrap_or(0);
    if omitted > 0 {
        out.push(format!("{omitted} more entry point(s); raise limit"));
    }
    for unit in list(reply, "units") {
        unit_lines(unit, &mut out);
    }
    unsaid(reply, &SAID, &mut out);
    gaps(reply, false, &mut out);
    // An ambiguous name, or nothing found: the calls that answer it.
    if reply["status"] != json!("ok") || (paths.is_empty() && entries.is_empty()) {
        for next in list(reply, "next") {
            out.push(format!(
                "next: {} {} ({})",
                next["tool"].as_str().unwrap_or(""),
                next["args"],
                next["why"].as_str().unwrap_or("")
            ));
        }
    }
    out.retain(|line| !line.is_empty());
    out.join("\n")
}

/// The chain after its first symbol; a file is written where it changes.
fn steps(chain: &[&str]) -> String {
    let file = |name: &str| name.split_once("::").map(|(file, _)| file.to_string());
    chain
        .windows(2)
        .map(|pair| match pair[1].split_once("::") {
            Some((_, symbol)) if file(pair[0]) == file(pair[1]) => symbol,
            _ => pair[1],
        })
        .collect::<Vec<_>>()
        .join(" -> ")
}

fn path_lines(path: &Value, mut sources: Option<&mut Sources>, out: &mut Vec<String>) {
    let chain = strings(&path["chain"]);
    out.push(chain.first().copied().unwrap_or("").to_string());
    for (step, call) in chain.iter().skip(1).zip(list(path, "calls")) {
        let file = call["file"].as_str().unwrap_or("");
        let mut line = format!("  -> {step} called at {file}:{}", call["line"]);
        if let Some(tier) = call["confidence_tier"].as_str()
            && matches!(tier, "MEDIUM" | "LOW")
        {
            line.push_str(&format!(" [{}]", tier.to_ascii_lowercase()));
        }
        if let (Some(sources), Some(number)) = (sources.as_deref_mut(), call["line"].as_i64())
            && let Some(source) = sources.line_naming(file, number, last_name(step))
        {
            line.push_str(&format!(": {source}"));
        }
        out.push(line);
    }
}

/// Where a path may go on at run time, and the groups the calls leave apart.
fn links(reply: &Value, mut sources: Option<&mut Sources>, out: &mut Vec<String>) {
    for group in list(reply, "groups") {
        out.push(format!("connected: {}", strings(group).join(", ")));
    }
    for link in list(reply, "possible_links") {
        let text = |key: &str| link[key].as_str().unwrap_or("");
        let mut line = format!(
            "possible {}: {} -> {} at {}:{}",
            text("kind"),
            text("from"),
            text("to"),
            text("file"),
            link["line"]
        );
        for key in ["site", "candidate", "same_name_count"] {
            if !is_empty(&link[key]) {
                match link[key].as_str() {
                    Some(value) => line.push_str(&format!(" {key}={value}")),
                    None => line.push_str(&format!(" {key}={}", link[key])),
                }
            }
        }
        if let (Some(sources), Some(number)) = (sources.as_deref_mut(), link["line"].as_i64())
            && let Some(source) =
                sources.line_naming(text("file"), number, last_name(text("candidate")))
        {
            line.push_str(&format!(": {source}"));
        }
        out.push(line);
    }
    if let Some(omitted) = reply["possible_links_omitted"].as_u64().filter(|n| *n > 0) {
        out.push(format!("{omitted} more possible link(s); raise limit"));
    }
}

fn unit_lines(unit: &Value, out: &mut Vec<String>) {
    let kinds: Vec<String> = unit["kinds"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(kind, count)| format!("{kind} {count}"))
        .collect();
    out.push(format!(
        "{}: {} ({})",
        unit["unit"].as_str().unwrap_or(""),
        unit["entry_point_count"],
        kinds.join(", ")
    ));
    let mut file = "";
    for entry in list(unit, "entry_points") {
        let name = entry["entry_point"].as_str().unwrap_or("");
        let (path, symbol) = name.split_once("::").unwrap_or((name, "(file)"));
        if path != file {
            out.push(format!("  {path}"));
            file = path;
        }
        out.push(format!(
            "    {symbol}:{} ({})",
            entry["line"],
            entry["kind"].as_str().unwrap_or("")
        ));
    }
    if let Some(omitted) = unit["entry_points_omitted"].as_u64().filter(|n| *n > 0) {
        out.push(format!("  {omitted} more; raise limit, or pass a target"));
    }
}
