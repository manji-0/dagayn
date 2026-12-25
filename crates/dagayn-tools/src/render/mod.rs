//! Replies as the text an MCP client reads: what was found grouped by file,
//! each place with the source line that backs it, and nothing the rows or the
//! summary already say
//! (docs/plans/AGENT-WORKFLOW-TARGET.md#decisions-2026-12-24).
//!
//! The JSON payload stays the tools' contract: `detail_level="verbose"`,
//! errors, `dagayn tool`, and Python callers get it unchanged. Only
//! `refactor_tool` is text at `verbose` too.

mod architecture;
mod ensure;
mod flow;
mod refactor;
mod review;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::coverage::splitlines;
use crate::pypath::realpath;
use crate::{Context, call};

/// Characters a reply holds before it drops its source lines.
const MINIMAL_CHARS: usize = 8_000;
const STANDARD_CHARS: usize = 32_000;
/// Source lines shown per row; further line numbers are listed.
const LINES_PER_ROW: usize = 3;
const LINE_CHARS: usize = 100;
/// A larger file is not read for its source lines.
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;

/// Row fields the text says another way, or that change no decision.
const ROW_FIELDS_SAID: [&str; 30] = [
    "confidence",
    "confidence_tier",
    "coverage_source",
    "evidence",
    "evidence_type",
    "file",
    "file_path",
    "id",
    "importer",
    "is_test",
    "kind",
    "language",
    "line",
    "line_end",
    "line_start",
    "lines",
    "name",
    "omitted_chars",
    "omitted_lines",
    "params",
    "parent_name",
    "qualified_name",
    "rank",
    "read_error",
    "resolved_by",
    "return_type",
    "score",
    "signature",
    "source_stale",
    "truncated",
];

/// Reply fields the text says another way, or that restate the request.
const REPLY_FIELDS_SAID: [&str; 34] = [
    "_repo",
    "_truncation",
    "answers",
    "candidates",
    "confidence",
    "depth",
    "depth_requested",
    "description",
    "exact_match_count",
    "exactness",
    "files",
    "missingness",
    "next",
    "original_target",
    "outside_module",
    "outside_module_count",
    "pattern",
    "query",
    "reachability",
    "resolution",
    "resolved_target",
    "result_count",
    "results",
    "results_complete",
    "search_mode",
    "source_coverage",
    "status",
    "summary",
    "target",
    "test_reach",
    "total",
    "truncated",
    "unresolved_count",
    "zero_result_reason",
];

/// Gaps that hold for most replies and do not weaken the rows shown. An
/// empty answer names them: there they may be why it is empty.
const ROUTINE_GAPS: [&str; 2] = ["missing_embeddings", "uncommitted_changes_may_be_unindexed"];

/// A `tools/call` answer: its text, and `structuredContent` where the text
/// is that JSON.
#[derive(Debug, PartialEq)]
pub struct Reply {
    pub text: String,
    pub structured: Option<Value>,
}

/// Answer `name(arguments)` as an MCP client reads it, or `None` to leave it
/// to the Python server.
pub fn mcp_reply(context: &Context, name: &str, arguments: &Value) -> Option<Reply> {
    let asked = mcp_arguments(name, arguments);
    let mut payload = call(context, name, &asked)?;
    if let Some(text) = render(name, arguments, &payload.value) {
        return Some(Reply {
            text,
            structured: None,
        });
    }
    // An error answers the arguments the client gave. Only a query's change,
    // so nothing that writes runs twice.
    if asked != *arguments {
        payload = call(context, name, arguments)?;
    }
    Some(Reply {
        text: payload.text,
        structured: Some(payload.value),
    })
}

/// The characters `name(arguments)` is rendered in; `None` where the reply
/// stays JSON.
fn budget(name: &str, arguments: &Value) -> Option<usize> {
    match name {
        // No level to ask for: a status line, and what is wrong.
        "ensure_graph_tool" => return Some(MINIMAL_CHARS),
        "query_graph_tool"
        | "semantic_search_nodes_tool"
        | "review_tool"
        | "architecture_analysis_tool"
        | "flow_tool"
        | "refactor_tool" => {}
        _ => return None,
    }
    match arguments.get("detail_level") {
        None => Some(STANDARD_CHARS),
        Some(level) => match level.as_str()? {
            "standard" => Some(STANDARD_CHARS),
            "minimal" => Some(MINIMAL_CHARS),
            // Agents ask for every edit this way; the JSON of one costs more.
            "verbose" if name == "refactor_tool" => Some(usize::MAX),
            _ => None,
        },
    }
}

/// The arguments to answer a rendered call with. A `minimal` query is
/// answered at `standard`, as are the scopes of `stability`, and a rename
/// with every edit: as text they fit where the JSON cut them.
pub fn mcp_arguments(name: &str, arguments: &Value) -> Value {
    let mut arguments = arguments.clone();
    // The tool's own default level is `minimal`, so no level counts as one.
    let stability = name == "architecture_analysis_tool"
        && arguments["mode"] == json!("stability")
        && budget(name, &arguments).is_some();
    let query = name == "query_graph_tool" && budget(name, &arguments) == Some(MINIMAL_CHARS);
    if (stability || query)
        && let Some(map) = arguments.as_object_mut()
    {
        map.insert("detail_level".into(), json!("standard"));
    }
    if name == "refactor_tool"
        && arguments["mode"] == json!("rename")
        && budget(name, &arguments).is_some()
        && let Some(map) = arguments.as_object_mut()
    {
        map.insert("detail_level".into(), json!("verbose"));
    }
    arguments
}

/// The text of a reply; `None` where it stays JSON: another tool, a detail
/// level that asks for the JSON, an error.
pub fn render(name: &str, arguments: &Value, reply: &Value) -> Option<String> {
    let budget = budget(name, arguments)?;
    let status = reply.get("status")?.as_str()?;
    if !matches!(status, "ok" | "degraded" | "ambiguous" | "partial") {
        return None;
    }
    let root = reply["_repo"]["repo_root"].as_str().map(PathBuf::from);
    let mut sources = Sources::new(root);
    match name {
        "ensure_graph_tool" => return Some(ensure::text(reply, status)),
        "review_tool" => return Some(review::text(reply, budget, &mut sources)),
        _ => {}
    }
    let write = |sources: Option<&mut Sources>| match name {
        "architecture_analysis_tool" => architecture::text(reply, sources),
        "flow_tool" => flow::text(reply, sources),
        "refactor_tool" => refactor::text(reply, sources),
        _ => reply_text(name, reply, status, sources),
    };
    let text = write(Some(&mut sources));
    if text.chars().count() <= budget {
        return Some(text);
    }
    Some(write(None))
}

fn reply_text(
    name: &str,
    reply: &Value,
    status: &str,
    mut sources: Option<&mut Sources>,
) -> String {
    let pattern = reply["pattern"].as_str().unwrap_or("");
    let rows = list(reply, "results");
    let complete = reply["results_complete"] == json!(true);
    let cut = reply["_truncation"].get("results").is_some();
    let mut out = Vec::new();
    if status == "degraded" {
        out.push("status: degraded".to_string());
    }
    if let Some(summary) = reply["summary"].as_str() {
        let mut line = summary.to_string();
        if let (Some(total), Some(count)) =
            (reply["total"].as_u64(), reply["result_count"].as_u64())
            && total > count
        {
            line.push_str(&format!(" of {total}; raise limit for more"));
        }
        out.push(line);
    }
    if !rows.is_empty() && pattern == "source_of" {
        out.extend(rows.iter().map(source_text));
    } else if !rows.is_empty() {
        if complete {
            out.push(format!("All {} row(s):", rows.len()));
        }
        let sites = match name {
            "semantic_search_nodes_tool" => Sites::Hits,
            _ => Sites::of(pattern, reply["target"].as_str().unwrap_or("")),
        };
        out.push(rows_text(rows, &sites, sources.as_deref_mut()));
    }
    for answer in list(reply, "answers") {
        out.push(answer_text(pattern, answer, sources.as_deref_mut()));
    }
    if reply.get("answers").is_none() {
        let candidates = list(reply, "candidates");
        if !candidates.is_empty() {
            out.push("Candidates:".into());
            out.push(rows_text(candidates, &Sites::Declaration, sources));
        }
    }
    let outside = list(reply, "outside_module");
    if !outside.is_empty() {
        out.push("Outside the target's module:".into());
        out.push(rows_text(outside, &Sites::Numbers, None));
    }
    if cut {
        let files: Vec<&str> = list(reply, "files")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        if !files.is_empty() {
            out.push(format!("files of all rows: {}", files.join(", ")));
        }
    }
    if rows.is_empty()
        && let Some(reach) = reply.get("test_reach").filter(|reach| !is_empty(reach))
    {
        out.push(format!("test_reach: {reach}"));
    }
    let limited = |key: &str| reply["reachability"][key] == json!(true);
    if limited("depth_limit_reached") || limited("truncated") {
        out.push(format!("reachability: {}", reply["reachability"]));
    }
    unsaid(reply, &REPLY_FIELDS_SAID, &mut out);
    gaps(reply, rows.is_empty(), &mut out);
    // A whole answer needs no next call, and agents took few of those
    // offered after one.
    if rows.is_empty() || cut || (!complete && name == "query_graph_tool") {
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

/// Every field with a value that `said` does not account for, so that a new
/// one is never dropped unsaid.
fn unsaid(reply: &Value, said: &[&str], out: &mut Vec<String>) {
    let Some(fields) = reply.as_object() else {
        return;
    };
    out.extend(
        fields
            .iter()
            .filter(|(key, value)| !said.contains(&key.as_str()) && !is_empty(value))
            .map(|(key, value)| format!("{key}: {value}")),
    );
}

/// A line per `missingness` item; the routine ones only on an empty answer.
fn gaps(reply: &Value, empty: bool, out: &mut Vec<String>) {
    for gap in list(reply, "missingness") {
        let code = gap["reason_code"].as_str().unwrap_or("");
        if !empty && ROUTINE_GAPS.contains(&code) {
            continue;
        }
        let mut line = format!(
            "gap: {code}: {}",
            gap["claim_effect"].as_str().unwrap_or("")
        );
        let files = strings(&gap["files"]);
        if !files.is_empty() {
            line.push_str(&format!(" ({})", listed(&files, NAMES)));
        }
        out.push(line);
    }
}

/// Names a list shows before it counts the rest.
const NAMES: usize = 10;

fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .map(|items| items.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

fn listed(names: &[&str], cap: usize) -> String {
    let mut text = names[..names.len().min(cap)].join(", ");
    if names.len() > cap {
        text.push_str(&format!(", +{} more", names.len() - cap));
    }
    text
}

/// One candidate's answer in an ambiguous reply.
fn answer_text(pattern: &str, answer: &Value, sources: Option<&mut Sources>) -> String {
    let target = answer["target"].as_str().unwrap_or("");
    let rows = list(answer, "results");
    let count = answer["result_count"].as_u64().unwrap_or(0);
    let shown = if answer["results_complete"] == json!(true) {
        "all".to_string()
    } else {
        format!("{} shown", rows.len())
    };
    let mut head = format!("## {target}: {count} row(s), {shown}");
    for key in ["outside_module_count", "tests_through_callers_count"] {
        if let Some(value) = answer.get(key) {
            head.push_str(&format!(", {key}={value}"));
        }
    }
    if rows.is_empty() {
        return head;
    }
    format!(
        "{head}\n{}",
        rows_text(rows, &Sites::of(pattern, target), sources)
    )
}

/// A `source_of` row: where the span is, then the span.
fn source_text(row: &Value) -> String {
    let name = row["qualified_name"].as_str().unwrap_or("");
    let mut head = format!("{name}:{}-{}", row["span_line_start"], row["span_line_end"]);
    if row["source_stale"] == json!(true) {
        head.push_str(" (the file changed since it was indexed)");
    }
    if let Some(omitted) = row["omitted_chars"].as_u64().filter(|omitted| *omitted > 0) {
        head.push_str(&format!(
            " (cut: {omitted} characters, {} lines omitted)",
            row["omitted_lines"]
        ));
    }
    match row["read_error"].as_str() {
        Some(error) => format!("{head} (not read: {error})"),
        None => format!("{head}\n{}", row["source"].as_str().unwrap_or("")),
    }
}

/// What a row's `lines` are, which decides the source line that backs it.
enum Sites {
    /// Lines of the row's own file that call this name.
    Calls(String),
    /// Lines of the row's own file that import this module.
    Imports(String),
    /// Lines of the target's file (a callee, an import), or none: the row's
    /// declaration is shown and the lines are numbers.
    Declaration,
    /// None: ranked search hits, whose `source` is the arm that found them.
    Hits,
    /// Line numbers only.
    Numbers,
}

impl Sites {
    fn of(pattern: &str, target: &str) -> Self {
        match pattern {
            "callers_of" => Self::Calls(last_name(target).to_string()),
            "importers_of" => Self::Imports(module_name(target).to_string()),
            _ => Self::Declaration,
        }
    }
}

/// `f` of `a/b.py::T.f`.
fn last_name(qualified: &str) -> &str {
    let member = qualified.rsplit("::").next().unwrap_or(qualified);
    member.rsplit('.').next().unwrap_or(member)
}

/// The name an import statement gives `path`: its stem, or the directory's
/// for a file that stands for its directory.
fn module_name(path: &str) -> &str {
    let path = path.split("::").next().unwrap_or(path);
    let mut parts = path.trim_end_matches('/').rsplit('/');
    let file = parts.next().unwrap_or("");
    let stem = file.split('.').next().unwrap_or(file);
    if matches!(stem, "__init__" | "index" | "mod" | "lib") {
        return parts.next().unwrap_or(stem);
    }
    stem
}

fn rows_text(rows: &[Value], sites: &Sites, mut sources: Option<&mut Sources>) -> String {
    let mut groups: Vec<(&str, Vec<String>)> = Vec::new();
    for row in rows {
        let (file, text) = row_text(row, sites, sources.as_deref_mut());
        // Search hits are ranked: a file's rows are grouped only where they
        // are next to each other.
        let slot = if matches!(sites, Sites::Hits) {
            groups.last_mut().filter(|(seen, _)| *seen == file)
        } else {
            groups.iter_mut().find(|(seen, _)| *seen == file)
        };
        match slot {
            Some((_, texts)) => texts.push(text),
            None => groups.push((file, vec![text])),
        }
    }
    let mut out = Vec::new();
    for (file, texts) in groups {
        if !file.is_empty() {
            out.push(file.to_string());
        }
        out.extend(texts);
    }
    out.join("\n")
}

/// The file a row is grouped under, and its lines.
fn row_text<'a>(
    row: &'a Value,
    sites: &Sites,
    mut sources: Option<&mut Sources>,
) -> (&'a str, String) {
    let field = |key: &str| row.get(key).and_then(Value::as_str);
    let qualified = field("qualified_name").unwrap_or("");
    let (file, symbol) = match qualified.split_once("::") {
        Some((file, symbol)) => (file, symbol),
        None => (
            field("file_path")
                .or_else(|| field("file"))
                .unwrap_or(qualified),
            qualified,
        ),
    };
    let symbol = if symbol == file || symbol.is_empty() {
        "(file)"
    } else {
        symbol
    };
    let mut text = format!("  {symbol}");
    if let Some(start) = row["line_start"].as_i64().filter(|_| symbol != "(file)") {
        text.push_str(&format!(":{start}-{}", row["line_end"]));
    }
    if let Some(kind) = field("kind").filter(|kind| !matches!(*kind, "Function" | "Test" | "File"))
    {
        text.push_str(&format!(" ({kind})"));
    }
    // A confidence is said where it is not high.
    if let Some(tier) = field("confidence_tier").or_else(|| field("confidence"))
        && !matches!(tier.to_ascii_lowercase().as_str(), "high" | "extracted")
    {
        text.push_str(&format!(" [{}]", tier.to_ascii_lowercase()));
    }
    if let Some(fields) = row.as_object() {
        for (key, value) in fields {
            if ROW_FIELDS_SAID.contains(&key.as_str())
                || is_empty(value)
                || (key == "source" && matches!(sites, Sites::Hits))
            {
                continue;
            }
            match value.as_str() {
                Some(value) => text.push_str(&format!(" {key}={value}")),
                None => text.push_str(&format!(" {key}={value}")),
            }
        }
    }
    let lines: Vec<i64> = match row.get("lines") {
        Some(Value::Array(lines)) => lines.iter().filter_map(Value::as_i64).collect(),
        _ => row
            .get("line")
            .and_then(Value::as_i64)
            .into_iter()
            .collect(),
    };
    // Past the first hop a line names the hop it goes through, not the target.
    let via = field("via").filter(|via| !via.is_empty());
    let site = match sites {
        Sites::Calls(name) => Some(via.map_or(name.as_str(), last_name)),
        Sites::Imports(name) => Some(via.map_or(name.as_str(), module_name)),
        Sites::Declaration | Sites::Hits | Sites::Numbers => None,
    };
    let mut bare = Vec::new();
    let mut shown = Vec::new();
    for line in &lines {
        let source = match (site, sources.as_deref_mut()) {
            (Some(name), Some(sources)) if shown.len() < LINES_PER_ROW => {
                sources.line_naming(file, *line, name)
            }
            _ => None,
        };
        match source {
            Some(source) => shown.push(format!("    {line}: {source}")),
            None => bare.push(line.to_string()),
        }
    }
    if !bare.is_empty() {
        text.push_str(&format!(" @{}", bare.join(",")));
    }
    if site.is_none()
        && !matches!(sites, Sites::Numbers)
        && symbol != "(file)"
        && let Some(start) = row["line_start"].as_i64()
        && let Some(sources) = sources
        && let Some(source) = sources.declaration(file, start, field("name").unwrap_or(symbol))
    {
        shown.push(format!("    {source}"));
    }
    for line in shown {
        text.push('\n');
        text.push_str(&line);
    }
    (file, text)
}

/// The repository's files, read once per reply.
struct Sources {
    root: Option<PathBuf>,
    files: HashMap<String, Option<Vec<String>>>,
}

impl Sources {
    fn new(root: Option<PathBuf>) -> Self {
        Self {
            root: root.and_then(|root| Some(PathBuf::from(realpath(root.to_str()?)?))),
            files: HashMap::new(),
        }
    }

    fn lines(&mut self, file: &str) -> Option<&[String]> {
        let root = self.root.as_deref()?;
        self.files
            .entry(file.to_string())
            .or_insert_with(|| read_lines(root, file))
            .as_deref()
    }

    /// The text of `line` where it holds `name`; the graph's line may be
    /// from before an edit, and a wrong line is worse than its number.
    fn line_naming(&mut self, file: &str, line: i64, name: &str) -> Option<String> {
        let index = usize::try_from(line).ok()?.checked_sub(1)?;
        let text = self.lines(file)?.get(index)?;
        (!name.is_empty() && text.contains(name)).then(|| clip(text))
    }

    /// The line declaring `name`: at `start`, or after its decorators.
    fn declaration(&mut self, file: &str, start: i64, name: &str) -> Option<String> {
        let index = usize::try_from(start).ok()?.checked_sub(1)?;
        let name = last_name(name);
        self.lines(file)?
            .iter()
            .skip(index)
            .take(5)
            .find(|text| !name.is_empty() && text.contains(name))
            .map(|text| clip(text))
    }
}

fn read_lines(root: &Path, file: &str) -> Option<Vec<String>> {
    // A notebook's lines are numbered within its code, not in its JSON.
    if file.is_empty() || file.ends_with(".ipynb") {
        return None;
    }
    let path = PathBuf::from(realpath(root.join(file).to_str()?)?);
    let size = std::fs::metadata(&path)
        .ok()
        .filter(|meta| meta.is_file())?;
    if !path.starts_with(root) || size.len() > MAX_FILE_BYTES {
        return None;
    }
    let raw = std::fs::read(&path).ok()?;
    let text = String::from_utf8_lossy(&raw);
    Some(splitlines(&text).into_iter().map(str::to_string).collect())
}

fn clip(line: &str) -> String {
    let line = line.trim();
    if line.chars().count() <= LINE_CHARS {
        return line.to_string();
    }
    line.chars().take(LINE_CHARS).chain(['…']).collect()
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null | Value::Bool(false) => true,
        Value::String(text) => text.is_empty(),
        Value::Array(items) => items.is_empty(),
        Value::Object(fields) => fields.is_empty(),
        _ => false,
    }
}
