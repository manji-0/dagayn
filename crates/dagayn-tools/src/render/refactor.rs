//! `refactor_tool`: the rename's lines, the unused symbols, or the findings,
//! each with its source line, and how far the repository was searched.

use serde_json::{Value, json};

use super::{Sources, gaps, is_empty, last_name, list, strings, unsaid};

/// Reply fields the text says another way, or that change no decision.
const SAID: [&str; 32] = [
    "_repo",
    "_truncation",
    "answerability",
    "ambiguous",
    "candidate_count",
    "candidates",
    "caveats",
    "created_at",
    "dead_code",
    "edits",
    "edits_omitted",
    "files",
    "findings",
    "findings_omitted",
    "missingness",
    "name_elsewhere",
    "names_unchecked",
    "name_elsewhere_omitted",
    "new_name",
    "next",
    "old_name",
    "refactor_id",
    "stats",
    "status",
    "summary",
    "suppressed",
    "target",
    "total",
    "type",
    "unnamed",
    "unnamed_omitted",
    "verification",
];

pub(super) fn text(reply: &Value, sources: Option<&mut Sources>) -> String {
    let mut out = vec![reply["summary"].as_str().unwrap_or("").to_string()];
    if reply["type"] == json!("rename") {
        rename(reply, sources, &mut out);
    } else if reply.get("dead_code").is_some() {
        dead_code(reply, sources, &mut out);
    }
    findings(reply, &mut out);
    unsaid(reply, &SAID, &mut out);
    gaps(reply, false, &mut out);
    out.retain(|line| !line.is_empty());
    out.join("\n")
}

fn rename(reply: &Value, mut sources: Option<&mut Sources>, out: &mut Vec<String>) {
    let name = last_name(reply["target"]["name"].as_str().unwrap_or(""));
    out.extend(
        list(reply, "warnings")
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string),
    );
    if reply["ambiguous"] == json!(true) {
        out.push("Candidates:".into());
        out.extend(list(reply, "candidates").iter().map(|candidate| {
            format!(
                "  {}:{}",
                candidate["qualified_name"].as_str().unwrap_or(""),
                candidate["line"]
            )
        }));
    }
    by_file(list(reply, "edits"), name, sources.as_deref_mut(), out);
    if let Some(omitted) = reply["edits_omitted"].as_u64().filter(|n| *n > 0) {
        out.push(format!("{omitted} more edit(s)"));
    }
    let elsewhere = list(reply, "name_elsewhere");
    let omitted = reply["name_elsewhere_omitted"].as_u64().unwrap_or(0);
    if elsewhere.is_empty() {
        out.push("No other line of the repository has the name.".into());
        return;
    }
    out.push(format!(
        "{} other line(s) have the name and are not in the edits (a name inside a multi-line \
         import, a namesake, a string, a comment, docs); check each:",
        elsewhere.len() as u64 + omitted
    ));
    by_file(elsewhere, name, sources, out);
    if omitted > 0 {
        out.push(format!("{omitted} more line(s)"));
    }
}

/// `line: source` under each file, in the order the files first appear.
fn by_file(places: &[Value], name: &str, mut sources: Option<&mut Sources>, out: &mut Vec<String>) {
    let mut groups: Vec<(&str, Vec<String>)> = Vec::new();
    for place in places {
        let file = place["file"].as_str().unwrap_or("");
        let line = place["line"].as_i64().unwrap_or(0);
        let mut text = format!("  {line}");
        if let Some(source) = sources
            .as_deref_mut()
            .and_then(|sources| sources.line_naming(file, line, name))
        {
            text.push_str(&format!(": {source}"));
        }
        if let Some(confidence) = place["confidence"].as_str().filter(|c| *c != "high") {
            text.push_str(&format!(" [{confidence}]"));
        }
        match groups.iter_mut().find(|(seen, _)| *seen == file) {
            Some((_, lines)) => lines.push(text),
            None => groups.push((file, vec![text])),
        }
    }
    for (file, lines) in groups {
        out.push(file.to_string());
        out.extend(lines);
    }
}

fn dead_code(reply: &Value, mut sources: Option<&mut Sources>, out: &mut Vec<String>) {
    let rows = list(reply, "dead_code");
    let searched = &reply["verification"];
    if searched["status"] == json!("complete") && !rows.is_empty() {
        out.push(format!(
            "Each name appears nowhere else in the {} files searched.",
            searched["files_scanned"]
        ));
    } else if !is_empty(searched) && searched["status"] != json!("complete") {
        out.push(format!("search for the names: {searched}"));
    }
    let mut file = "";
    for row in rows {
        let name = row["qualified_name"].as_str().unwrap_or("");
        let (path, symbol) = name.split_once("::").unwrap_or(("", name));
        if path != file {
            out.push(path.to_string());
            file = path;
        }
        let mut line = format!("  {symbol}:{}", row["line"]);
        if row["public_api_candidate"] == json!(true) {
            line.push_str(" (public: may have users outside the repository)");
        }
        out.push(line);
        if let (Some(sources), Some(start)) = (sources.as_deref_mut(), row["line"].as_i64())
            && let Some(source) = sources.declaration(path, start, symbol)
        {
            out.push(format!("    {source}"));
        }
    }
    let total = reply["total"].as_u64().unwrap_or(0);
    let shown = rows.len() as u64;
    if total > shown {
        out.push(format!("{} more; raise limit", total - shown));
    }
    if let Some(reasons) = reply["suppressed"].as_object().filter(|r| !r.is_empty()) {
        let reasons: Vec<String> = reasons
            .iter()
            .map(|(reason, count)| format!("{reason} {count}"))
            .collect();
        out.push(format!("left out: {}", reasons.join(", ")));
    }
    if searched["status"] == json!("complete") {
        unnamed(reply, out);
    }
    if !rows.is_empty() {
        out.push(
            "Before deleting, check for dynamic dispatch, registration, and reflection.".into(),
        );
    }
}

/// The rest of the scope: what else is named only at its definition, and
/// that nothing more is.
fn unnamed(reply: &Value, out: &mut Vec<String>) {
    let rows = list(reply, "unnamed");
    let omitted = reply["unnamed_omitted"].as_u64().unwrap_or(0);
    if !rows.is_empty() {
        out.push(format!(
            "{} left out though their name appears nowhere else, because a decorator, a base \
             class, a framework, or the language may use them:",
            rows.len() as u64 + omitted
        ));
    }
    for row in rows {
        let mut line = format!(
            "  {}:{}",
            row["qualified_name"].as_str().unwrap_or(""),
            row["line"]
        );
        let decorators = strings(&row["decorators"]);
        if !decorators.is_empty() {
            line.push_str(&format!(" @{}", decorators.join(" @")));
        }
        let bases: Vec<&str> = strings(&row["bases"]).into_iter().map(last_name).collect();
        if !bases.is_empty() {
            line.push_str(&format!(" (base {})", bases.join(", ")));
        }
        out.push(line);
    }
    if omitted > 0 {
        out.push(format!("{omitted} more; narrow with file_pattern"));
    }
    let but = match reply["names_unchecked"].as_u64().unwrap_or(0) {
        0 => String::new(),
        n => format!(" (but {n} not searched for: the name is not one identifier)"),
    };
    out.push(format!(
        "Every other function and class in scope, tests and fixtures aside, has its name on \
         another line of the files searched{but}."
    ));
}

/// Findings under a line for their kind and action, which all of one kind
/// share.
pub(super) fn findings(reply: &Value, out: &mut Vec<String>) {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for finding in list(reply, "findings") {
        let head = format!(
            "{}: {}",
            finding["kind"].as_str().unwrap_or(""),
            finding["action"].as_str().unwrap_or("")
        );
        let line = finding_line(finding);
        match groups.iter_mut().find(|(seen, _)| *seen == head) {
            Some((_, lines)) => lines.push(line),
            None => groups.push((head, vec![line])),
        }
    }
    for (head, lines) in groups {
        out.push(head);
        out.extend(lines);
    }
    if let Some(omitted) = reply["findings_omitted"]
        .as_object()
        .filter(|o| !o.is_empty())
    {
        let omitted: Vec<String> = omitted
            .iter()
            .map(|(kind, count)| format!("{kind} {count}"))
            .collect();
        out.push(format!("not shown: {}", omitted.join(", ")));
    }
}

const FINDING_SAID: [&str; 5] = ["action", "file", "kind", "line", "claim"];

fn finding_line(finding: &Value) -> String {
    let file = finding["file"].as_str().unwrap_or("");
    let mut line = match finding["line"].as_i64() {
        Some(number) => format!("  {file}:{number}"),
        None => format!("  {file}"),
    };
    // The head says what an unused symbol is; the claim repeats it.
    if finding["kind"] == json!("unused_symbol") {
        let name = finding["qualified_name"].as_str().unwrap_or("");
        let symbol = name.split_once("::").map_or(name, |(_, symbol)| symbol);
        return format!("{line} {symbol}");
    }
    let claim = finding["claim"].as_str().unwrap_or("");
    if !claim.is_empty() {
        line.push_str(&format!(" {claim}"));
    }
    if let Some(fields) = finding.as_object() {
        for (key, value) in fields {
            // A claim names its symbol and states its evidence.
            let stated = !claim.is_empty() && matches!(key.as_str(), "evidence" | "qualified_name");
            if stated || FINDING_SAID.contains(&key.as_str()) || is_empty(value) {
                continue;
            }
            match value.as_str() {
                Some(value) => line.push_str(&format!(" {key}={value}")),
                None => line.push_str(&format!(" {key}={value}")),
            }
        }
    }
    line
}
