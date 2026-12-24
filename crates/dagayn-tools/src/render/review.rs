//! `review_tool`: what to check first, then what no test reaches, then the
//! commands that run the tests.

use serde_json::{Value, json};

use super::{NAMES, Sources, gaps, is_empty, last_name, list, listed, strings, unsaid};

/// Reply fields the text says another way, or that the diff shows.
const SAID: [&str; 23] = [
    "_repo",
    "_truncation",
    "base",
    "change_entity_summary",
    "change_file_source_counts",
    "change_file_sources",
    "changed_file_count",
    "changed_files",
    "changed_function_count",
    "changed_functions",
    "entry_points",
    "entry_points_omitted",
    "findings",
    "findings_omitted",
    "missingness",
    "mode",
    "next",
    "reached_callers",
    "status",
    "summary",
    "symbol_delta",
    "truncated",
    "unmapped_changed_files",
];

/// Finding fields its lines say another way.
const FINDING_SAID: [&str; 11] = [
    "action",
    "after",
    "before",
    "claim",
    "evidence",
    "file",
    "kind",
    "line",
    "qualified_name",
    "renamed_to",
    "sites",
];

/// The reply in at most `budget` characters: over it, first without source
/// lines and with shorter lists, then cut, saying so.
pub(super) fn text(reply: &Value, budget: usize, sources: &mut Sources) -> String {
    let long = lines(reply, NAMES, Some(sources)).join("\n");
    if long.chars().count() <= budget {
        return long;
    }
    let short = lines(reply, 3, None);
    let mut size = 0;
    let kept = short
        .iter()
        .take_while(|line| {
            size += line.chars().count() + 1;
            // Room for the note below.
            size + 80 <= budget
        })
        .count();
    let mut text = short[..kept].join("\n");
    if kept < short.len() {
        text.push_str(&format!(
            "\ncut: {} more line(s); pass changed_files to review fewer files",
            short.len() - kept
        ));
    }
    text
}

fn lines(reply: &Value, names: usize, mut sources: Option<&mut Sources>) -> Vec<String> {
    let mut out = Vec::new();
    let mut summary = reply["summary"].as_str().unwrap_or("").to_string();
    if let Some(base) = reply["base"].as_str() {
        summary.push_str(&format!(" (base {base})"));
    }
    out.push(summary);
    let findings = list(reply, "findings");
    let of_kind = |kind: &'static str| findings.iter().filter(move |f| f["kind"] == json!(kind));
    for finding in findings {
        if !matches!(
            finding["kind"].as_str(),
            Some("untested_change" | "tests_to_run")
        ) {
            problem(finding, sources.as_deref_mut(), &mut out);
        }
    }
    let mut untested = of_kind("untested_change").peekable();
    if untested.peek().is_some() {
        out.push("untested_change: no test reaches these, directly or through callers".into());
        out.extend(untested.map(|finding| untested_file(finding, names)));
    }
    out.extend(commands(of_kind("tests_to_run"), names));
    if let Some(omitted) = reply.get("findings_omitted").filter(|o| !is_empty(o)) {
        out.push(format!("findings_omitted: {omitted}"));
    }
    for entry in list(reply, "entry_points") {
        out.push(entry_point(entry));
    }
    if let Some(omitted) = reply["entry_points_omitted"].as_u64().filter(|n| *n > 0) {
        out.push(format!("{omitted} more entry point(s)"));
    }
    // Asked for with `include_source`.
    for function in list(reply, "changed_functions") {
        if let Some(source) = function["source"].as_str() {
            out.push(format!(
                "{}:{}-{}",
                function["qualified_name"].as_str().unwrap_or(""),
                function["line_start"],
                function["line_end"]
            ));
            out.extend(source.lines().map(str::to_string));
        }
    }
    let unmapped = strings(&reply["unmapped_changed_files"]);
    if !unmapped.is_empty() {
        let total = reply["_truncation"]["unmapped_changed_files"]["total"]
            .as_u64()
            .map_or(unmapped.len(), |total| total as usize);
        let shown = unmapped.len().min(names);
        let mut line = format!(
            "{total} changed file(s) with no changed symbol in the graph: {}",
            unmapped[..shown].join(", ")
        );
        if total > shown {
            line.push_str(&format!(", +{} more", total - shown));
        }
        out.push(line);
    }
    unsaid(reply, &SAID, &mut out);
    gaps(reply, false, &mut out);
    out
}

/// A finding to act on: the claim, then each place with its source line.
fn problem(finding: &Value, mut sources: Option<&mut Sources>, out: &mut Vec<String>) {
    let text = |key: &str| finding[key].as_str().unwrap_or("");
    let mut head = format!("{}: {}", text("kind"), place(finding));
    let name = text("qualified_name");
    if !name.is_empty() && name != text("file") {
        head.push_str(&format!(" {name}"));
    }
    out.push(head);
    out.push(format!("  {}", text("claim")));
    if !text("before").is_empty() {
        out.push(format!("  was {}", text("before")));
    }
    // `evidence` is the graph's reason; a finding with `sites` shows those.
    let sites = list(finding, "sites");
    let named = last_name(name);
    for site in sites {
        let mut line = format!(
            "  {} in {}",
            place(site),
            site["qualified_name"].as_str().unwrap_or("")
        );
        if let Some(confidence) = site["confidence"].as_str().filter(|c| *c != "high") {
            line.push_str(&format!(" [{confidence}]"));
        }
        out.push(line);
        if let (Some(sources), Some(file), Some(number)) = (
            sources.as_deref_mut(),
            site["file"].as_str(),
            site["line"].as_i64(),
        ) && let Some(source) = sources.line_naming(file, number, named)
        {
            out.push(format!("    {source}"));
        }
    }
    if sites.is_empty() {
        out.extend(
            list(finding, "evidence")
                .iter()
                .map(|item| format!("  {}", pairs(item))),
        );
    }
    let mut rest = Vec::new();
    unsaid(finding, &FINDING_SAID, &mut rest);
    out.extend(rest.into_iter().map(|line| format!("  {line}")));
}

fn pairs(item: &Value) -> String {
    let Some(fields) = item.as_object() else {
        return item.to_string();
    };
    let fields: Vec<String> = fields
        .iter()
        .filter(|(_, value)| !is_empty(value))
        .map(|(key, value)| match value.as_str() {
            Some(text) => format!("{key}={text}"),
            None => format!("{key}={value}"),
        })
        .collect();
    fields.join(" ")
}

/// `file:line`.
fn place(item: &Value) -> String {
    let file = item["file"].as_str().unwrap_or("");
    match item["line"].as_i64() {
        Some(line) => format!("{file}:{line}"),
        None => file.to_string(),
    }
}

/// `  file: a, T.b, +3 more`.
fn untested_file(finding: &Value, names: usize) -> String {
    let file = finding["file"].as_str().unwrap_or("");
    let symbols: Vec<&str> = strings(&finding["targets"])
        .into_iter()
        .map(|target| target.split_once("::").map_or(target, |(_, symbol)| symbol))
        .collect();
    let count = finding["function_count"]
        .as_u64()
        .map_or(symbols.len(), |count| count as usize);
    let shown = symbols.len().min(names);
    let mut line = format!("  {file}: {}", symbols[..shown].join(", "));
    if count > shown {
        line.push_str(&format!(", +{} more", count - shown));
    }
    line
}

/// One line per command: test files of one crate share theirs.
fn commands<'a>(findings: impl Iterator<Item = &'a Value>, names: usize) -> Vec<String> {
    let mut runs: Vec<(&str, u64)> = Vec::new();
    let mut without = Vec::new();
    for finding in findings {
        let count = finding["test_count"].as_u64().unwrap_or(0);
        match finding["command"].as_str() {
            Some(command) => match runs.iter_mut().find(|(seen, _)| *seen == command) {
                Some((_, total)) => *total += count,
                None => runs.push((command, count)),
            },
            None => without.push(format!(
                "tests_to_run: {}",
                listed(&strings(&finding["targets"]), names)
            )),
        }
    }
    runs.into_iter()
        .map(|(command, count)| format!("run: {command} ({count} test(s))"))
        .chain(without)
        .collect()
}

/// `  a.py::main:3 (entry_kind): a.py::main -> b.py::f`.
fn entry_point(entry: &Value) -> String {
    let mut line = format!(
        "  {}:{} ({})",
        entry["entry_point"].as_str().unwrap_or(""),
        entry["line"],
        entry["kind"].as_str().unwrap_or("")
    );
    let chain = strings(&entry["chain"]);
    if chain.len() > 1 {
        line.push_str(&format!(": {}", chain.join(" -> ")));
    }
    line
}
