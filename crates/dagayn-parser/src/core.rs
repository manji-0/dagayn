//! Rust parser crate.
//!
//! The migration target is for this crate to own file discovery, language
//! detection, parser orchestration, Markdown, Terraform, and notebook
//! extraction. During Phase 1 it starts with parseable-file filtering so Python
//! can shrink back toward CLI/MCP interfaces.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use serde_json::{Value, json};

#[path = "bash.rs"]
mod bash;
#[path = "c_like.rs"]
mod c_like;
#[path = "csharp.rs"]
mod csharp;
#[path = "dart.rs"]
mod dart;
#[path = "discovery.rs"]
mod discovery;
#[path = "documentation_directives.rs"]
mod documentation_directives;
#[path = "elixir.rs"]
mod elixir;
#[path = "extractor_version.rs"]
mod extractor_version;
#[path = "file_only.rs"]
mod file_only;
#[path = "gdscript.rs"]
mod gdscript;
#[path = "go.rs"]
mod go;
#[path = "java.rs"]
mod java;
#[path = "jni.rs"]
mod jni;
#[path = "js_calls.rs"]
mod js_calls;
#[path = "js_declarations.rs"]
mod js_declarations;
#[path = "js_decorators.rs"]
mod js_decorators;
#[path = "js_frameworks.rs"]
mod js_frameworks;
#[path = "js_heritage.rs"]
mod js_heritage;
#[path = "js_like.rs"]
mod js_like;
#[path = "js_members.rs"]
mod js_members;
#[path = "js_modules/mod.rs"]
mod js_modules;
#[path = "js_namespaces.rs"]
mod js_namespaces;
#[path = "js_objects.rs"]
mod js_objects;
#[path = "js_resolve.rs"]
mod js_resolve;
#[path = "js_sfc.rs"]
mod js_sfc;
#[path = "js_tests.rs"]
mod js_tests;
#[path = "js_types.rs"]
mod js_types;
#[path = "js_workspace.rs"]
mod js_workspace;
#[path = "julia.rs"]
mod julia;
#[path = "kotlin.rs"]
mod kotlin;
#[path = "lua.rs"]
mod lua;
#[path = "markdown.rs"]
mod markdown;
#[path = "member_calls.rs"]
mod member_calls;
#[path = "ownership.rs"]
mod ownership;
#[path = "parsers.rs"]
mod parsers;
#[path = "perl.rs"]
mod perl;
#[path = "php.rs"]
mod php;
#[path = "python/mod.rs"]
mod python;
#[path = "r.rs"]
mod r;
#[path = "ruby.rs"]
mod ruby;
#[path = "rust_lang/mod.rs"]
mod rust_lang;
#[path = "scala.rs"]
mod scala;
#[path = "stdlib/mod.rs"]
mod stdlib;
#[path = "swift.rs"]
mod swift;
#[path = "terraform.rs"]
mod terraform;
#[path = "terraform_bridges.rs"]
mod terraform_bridges;
#[path = "terraform_collect.rs"]
mod terraform_collect;
#[path = "types.rs"]
mod types;
#[path = "util.rs"]
mod util;
#[path = "zig.rs"]
mod zig;

pub use discovery::{
    IgnoreRules, collect_parseable_files, collect_vcs_scope, detect_language, filter_ignored_paths,
    filter_incremental_candidates, filter_parseable_files, load_ignore_patterns,
};
pub use extractor_version::{EXTRACTOR_VERSIONS, ExtractorVersion, extractor_versions};
pub use go::go_test_file;
pub use js_resolve::strip_jsonc_comments;
pub use js_sfc::{parse_svelte, parse_vue};
pub use rust_lang::modules::RustModuleCache;
pub use types::{EdgeKind, FilePath, NodeKind, ParsedEdge, ParsedNode};

use ownership::{RustOwnedPathKind, rust_owned_path_kind, rust_owned_path_kind_for_source};
use parsers::*;
use util::{contains_ascii_ignore_case, node_text, sha256_hex, starts_with_ascii_ignore_case};

#[cfg(test)]
pub(crate) use discovery::{build_globset, should_ignore, walk_files};
#[cfg(all(
    test,
    feature = "lang-javascript",
    feature = "lang-typescript",
    feature = "lang-tsx"
))]
use js_like::parse_javascript_like;

pub struct RustOwnedParser {
    markdown_parser: Option<tree_sitter::Parser>,
    terraform_parser: Option<tree_sitter::Parser>,
    rust_parser: Option<tree_sitter::Parser>,
    javascript_parser: Option<tree_sitter::Parser>,
    typescript_parser: Option<tree_sitter::Parser>,
    tsx_parser: Option<tree_sitter::Parser>,
    bash_parser: Option<tree_sitter::Parser>,
    go_parser: Option<tree_sitter::Parser>,
    java_parser: Option<tree_sitter::Parser>,
    ruby_parser: Option<tree_sitter::Parser>,
    csharp_parser: Option<tree_sitter::Parser>,
    php_parser: Option<tree_sitter::Parser>,
    kotlin_parser: Option<tree_sitter::Parser>,
    scala_parser: Option<tree_sitter::Parser>,
    dart_parser: Option<tree_sitter::Parser>,
    lua_parser: Option<tree_sitter::Parser>,
    c_parser: Option<tree_sitter::Parser>,
    cpp_parser: Option<tree_sitter::Parser>,
    objc_parser: Option<tree_sitter::Parser>,
    elixir_parser: Option<tree_sitter::Parser>,
    gdscript_parser: Option<tree_sitter::Parser>,
    r_parser: Option<tree_sitter::Parser>,
    julia_parser: Option<tree_sitter::Parser>,
    perl_parser: Option<tree_sitter::Parser>,
    vue_parser: Option<tree_sitter::Parser>,
    svelte_parser: Option<tree_sitter::Parser>,
    zig_parser: Option<tree_sitter::Parser>,
    swift_parser: Option<tree_sitter::Parser>,
    javascript_export_cache: js_modules::JavaScriptExportCache,
    javascript_module_cache: js_modules::JavaScriptModuleCache,
    javascript_tsconfig_cache: js_modules::JavaScriptTsconfigCache,
    javascript_workspace_cache: js_workspace::JavaScriptWorkspaceCache,
    rust_module_cache: Arc<RustModuleCache>,
}

impl RustOwnedParser {
    pub fn new() -> Self {
        Self::with_rust_modules(Arc::default())
    }

    /// A parser that shares `rust_module_cache` with the others of its batch.
    pub fn with_rust_modules(rust_module_cache: Arc<RustModuleCache>) -> Self {
        Self {
            markdown_parser: None,
            terraform_parser: None,
            rust_parser: None,
            javascript_parser: None,
            typescript_parser: None,
            tsx_parser: None,
            bash_parser: None,
            go_parser: None,
            java_parser: None,
            ruby_parser: None,
            csharp_parser: None,
            php_parser: None,
            kotlin_parser: None,
            scala_parser: None,
            dart_parser: None,
            lua_parser: None,
            c_parser: None,
            cpp_parser: None,
            objc_parser: None,
            elixir_parser: None,
            gdscript_parser: None,
            r_parser: None,
            julia_parser: None,
            perl_parser: None,
            vue_parser: None,
            svelte_parser: None,
            zig_parser: None,
            swift_parser: None,
            javascript_export_cache: Default::default(),
            javascript_module_cache: Default::default(),
            javascript_tsconfig_cache: Default::default(),
            javascript_workspace_cache: Default::default(),
            rust_module_cache,
        }
    }

    pub fn parse_file(
        &mut self,
        file_path: &str,
        source: &[u8],
    ) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
        self.parse_file_in_repo(None, file_path, source)
    }

    pub fn parse_file_in_repo(
        &mut self,
        repo_root: Option<&Path>,
        file_path: &str,
        source: &[u8],
    ) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
        let (mut nodes, mut edges) = self.parse_file_dispatch(repo_root, file_path, source);
        drop_malformed_names(&mut nodes, &mut edges);
        collapse_duplicate_nodes(&mut nodes, &mut edges);
        contain_in_file(file_path, &nodes, &mut edges);
        (nodes, edges)
    }

    fn parse_file_dispatch(
        &mut self,
        repo_root: Option<&Path>,
        file_path: &str,
        source: &[u8],
    ) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
        let kind = rust_owned_path_kind_for_source(file_path, source);
        if !kind.grammar_enabled() {
            // Built without this language's `lang-*` feature: keep the file
            // (a File node) rather than drop it or run the extractor's
            // no-grammar fallback. Never taken in the default build.
            return file_only::parse_file_only(file_path, source, kind.file_language());
        }
        match kind {
            RustOwnedPathKind::Markdown => {
                if python::looks_like_marimo_md(source) {
                    ensure_parser(&mut self.markdown_parser, new_markdown_parser);
                    python::parse_marimo_md_with_parser(
                        file_path,
                        source,
                        self.markdown_parser.as_mut(),
                        repo_root,
                    )
                } else {
                    markdown::parse_markdown_with_parser(
                        file_path,
                        source,
                        parser_slot(&mut self.markdown_parser, new_markdown_parser),
                    )
                }
            }
            RustOwnedPathKind::Terraform => terraform::parse_terraform_with_parser(
                file_path,
                source,
                parser_slot(&mut self.terraform_parser, new_terraform_parser),
            ),
            RustOwnedPathKind::Rust => rust_lang::parse_rust_with_parser(
                file_path,
                source,
                parser_slot(&mut self.rust_parser, new_rust_parser),
                repo_root.map(|root| (root, &*self.rust_module_cache)),
            ),
            RustOwnedPathKind::Python => python::parse_python(file_path, source, repo_root),
            RustOwnedPathKind::Notebook => python::parse_notebook(file_path, source, repo_root),
            RustOwnedPathKind::JavaScript => js_like::parse_javascript_like_with_parser(
                file_path,
                source,
                "javascript",
                parser_slot(&mut self.javascript_parser, new_javascript_parser),
                repo_root,
                js_modules::JavaScriptCaches {
                    export: Some(&self.javascript_export_cache),
                    module: Some(&self.javascript_module_cache),
                    tsconfig: Some(&self.javascript_tsconfig_cache),
                    workspace: Some(&self.javascript_workspace_cache),
                },
            ),
            RustOwnedPathKind::TypeScript => js_like::parse_javascript_like_with_parser(
                file_path,
                source,
                "typescript",
                parser_slot(&mut self.typescript_parser, new_typescript_parser),
                repo_root,
                js_modules::JavaScriptCaches {
                    export: Some(&self.javascript_export_cache),
                    module: Some(&self.javascript_module_cache),
                    tsconfig: Some(&self.javascript_tsconfig_cache),
                    workspace: Some(&self.javascript_workspace_cache),
                },
            ),
            RustOwnedPathKind::Tsx => js_like::parse_javascript_like_with_parser(
                file_path,
                source,
                "tsx",
                parser_slot(&mut self.tsx_parser, new_tsx_parser),
                repo_root,
                js_modules::JavaScriptCaches {
                    export: Some(&self.javascript_export_cache),
                    module: Some(&self.javascript_module_cache),
                    tsconfig: Some(&self.javascript_tsconfig_cache),
                    workspace: Some(&self.javascript_workspace_cache),
                },
            ),
            RustOwnedPathKind::Bash => bash::parse_bash_with_parser(
                file_path,
                source,
                parser_slot(&mut self.bash_parser, new_bash_parser),
                repo_root,
            ),
            RustOwnedPathKind::Go => go::parse_go_with_parser(
                file_path,
                source,
                parser_slot(&mut self.go_parser, new_go_parser),
                repo_root,
            ),
            RustOwnedPathKind::Java => java::parse_java_with_parser(
                file_path,
                source,
                parser_slot(&mut self.java_parser, new_java_parser),
                repo_root,
            ),
            RustOwnedPathKind::Ruby => ruby::parse_ruby_with_parser(
                file_path,
                source,
                parser_slot(&mut self.ruby_parser, new_ruby_parser),
            ),
            RustOwnedPathKind::CSharp => csharp::parse_csharp_with_parser(
                file_path,
                source,
                parser_slot(&mut self.csharp_parser, new_csharp_parser),
            ),
            RustOwnedPathKind::Php => php::parse_php_with_parser(
                file_path,
                source,
                parser_slot(&mut self.php_parser, new_php_parser),
            ),
            RustOwnedPathKind::Kotlin => kotlin::parse_kotlin_with_parser(
                file_path,
                source,
                parser_slot(&mut self.kotlin_parser, new_kotlin_parser),
            ),
            RustOwnedPathKind::Scala => scala::parse_scala_with_parser(
                file_path,
                source,
                parser_slot(&mut self.scala_parser, new_scala_parser),
            ),
            RustOwnedPathKind::Dart => dart::parse_dart_with_parser(
                file_path,
                source,
                parser_slot(&mut self.dart_parser, new_dart_parser),
                repo_root,
            ),
            RustOwnedPathKind::Lua => lua::parse_lua_with_parser(
                file_path,
                source,
                parser_slot(&mut self.lua_parser, new_lua_parser),
            ),
            RustOwnedPathKind::C => c_like::parse_c_with_parser(
                file_path,
                source,
                parser_slot(&mut self.c_parser, new_c_parser),
                repo_root,
            ),
            RustOwnedPathKind::Cpp => c_like::parse_cpp_with_parser(
                file_path,
                source,
                parser_slot(&mut self.cpp_parser, new_cpp_parser),
                repo_root,
            ),
            RustOwnedPathKind::ObjC => c_like::parse_objc_with_parser(
                file_path,
                source,
                parser_slot(&mut self.objc_parser, new_objc_parser),
                repo_root,
            ),
            RustOwnedPathKind::Elixir => elixir::parse_elixir_with_parser(
                file_path,
                source,
                parser_slot(&mut self.elixir_parser, new_elixir_parser),
            ),
            RustOwnedPathKind::Gdscript => gdscript::parse_gdscript_with_parser(
                file_path,
                source,
                parser_slot(&mut self.gdscript_parser, new_gdscript_parser),
            ),
            RustOwnedPathKind::R => r::parse_r_with_parser(
                file_path,
                source,
                parser_slot(&mut self.r_parser, new_r_parser),
            ),
            RustOwnedPathKind::Julia => julia::parse_julia_with_parser(
                file_path,
                source,
                parser_slot(&mut self.julia_parser, new_julia_parser),
                repo_root,
            ),
            RustOwnedPathKind::Perl => perl::parse_perl_with_parser(
                file_path,
                source,
                parser_slot(&mut self.perl_parser, new_perl_parser),
            ),
            RustOwnedPathKind::Vue => {
                ensure_parser(&mut self.vue_parser, new_vue_parser);
                ensure_parser(&mut self.javascript_parser, new_javascript_parser);
                ensure_parser(&mut self.typescript_parser, new_typescript_parser);
                js_sfc::parse_vue_with_parsers(
                    file_path,
                    source,
                    self.vue_parser.as_mut(),
                    self.javascript_parser.as_mut(),
                    self.typescript_parser.as_mut(),
                    repo_root,
                    js_modules::JavaScriptCaches {
                        export: Some(&self.javascript_export_cache),
                        module: Some(&self.javascript_module_cache),
                        tsconfig: Some(&self.javascript_tsconfig_cache),
                        workspace: Some(&self.javascript_workspace_cache),
                    },
                )
            }
            RustOwnedPathKind::Svelte => {
                ensure_parser(&mut self.svelte_parser, new_svelte_parser);
                ensure_parser(&mut self.javascript_parser, new_javascript_parser);
                ensure_parser(&mut self.typescript_parser, new_typescript_parser);
                js_sfc::parse_svelte_with_parsers(
                    file_path,
                    source,
                    self.svelte_parser.as_mut(),
                    self.javascript_parser.as_mut(),
                    self.typescript_parser.as_mut(),
                    repo_root,
                    js_modules::JavaScriptCaches {
                        export: Some(&self.javascript_export_cache),
                        module: Some(&self.javascript_module_cache),
                        tsconfig: Some(&self.javascript_tsconfig_cache),
                        workspace: Some(&self.javascript_workspace_cache),
                    },
                )
            }
            RustOwnedPathKind::Zig => zig::parse_zig_with_parser(
                file_path,
                source,
                parser_slot(&mut self.zig_parser, new_zig_parser),
                repo_root,
            ),
            RustOwnedPathKind::PowerShell => {
                file_only::parse_file_only(file_path, source, kind.file_language())
            }
            RustOwnedPathKind::Swift => {
                ensure_parser(&mut self.swift_parser, new_swift_parser);
                swift::parse_swift_with_parser(file_path, source, self.swift_parser.as_mut())
            }
            RustOwnedPathKind::Unsupported => (Vec::new(), Vec::new()),
        }
    }
}

/// Drops symbols no source could declare: an empty name, or a name or edge
/// target spanning lines. tree-sitter's error recovery produces them from a
/// file mid-edit (an unterminated string swallows the following lines), and
/// the next parse of the finished file replaces them anyway. Documentation
/// sections keep their multi-line text.
fn drop_malformed_names(nodes: &mut Vec<ParsedNode>, edges: &mut Vec<ParsedEdge>) {
    let malformed = |name: &str| name.trim().is_empty() || name.contains(['\n', '\r']);
    let mut dropped = std::collections::HashSet::new();
    nodes.retain(|node| {
        let keep = matches!(
            node.kind,
            NodeKind::File | NodeKind::DocSection | NodeKind::DocBody
        ) || !malformed(&node.name);
        if !keep {
            dropped.insert(qualified_name_of(node));
        }
        keep
    });
    edges.retain(|edge| {
        !malformed(&edge.target)
            && !dropped.contains(&edge.source)
            && !dropped.contains(&edge.target)
    });
}

fn qualified_name_of(node: &ParsedNode) -> String {
    match (node.kind, &node.parent_name) {
        (NodeKind::File, _) => node.file_path.to_string(),
        (_, Some(parent)) => format!("{}::{parent}.{}", node.file_path, node.name),
        (_, None) => format!("{}::{}", node.file_path, node.name),
    }
}

/// One qualified name, one node. Overloads (Java, C++, Swift, Kotlin),
/// multi-clause functions (Elixir), `#ifdef` alternatives (C), redefinitions
/// (shell, Ruby), and an Objective-C `@interface` plus `@implementation`
/// share a qualified name. The graph store keeps the last write for a name,
/// so the surviving node used to depend on declaration order. They now merge
/// into the first: spanning every definition, a test if any is, with
/// `merged_declarations: n`; the duplicate CONTAINS edges go. JavaScript
/// merges its own duplicates first, with language-specific detail.
fn collapse_duplicate_nodes(nodes: &mut Vec<ParsedNode>, edges: &mut Vec<ParsedEdge>) {
    let mut first: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut merged: Vec<Option<usize>> = vec![None; nodes.len()];
    for index in 0..nodes.len() {
        let qualified = qualified_name_of(&nodes[index]);
        match first.get(&qualified) {
            Some(&primary) => merged[index] = Some(primary),
            None => {
                first.insert(qualified, index);
            }
        }
    }
    if merged.iter().all(Option::is_none) {
        return;
    }
    let mut counts = vec![1usize; nodes.len()];
    for index in 0..nodes.len() {
        let Some(primary) = merged[index] else {
            continue;
        };
        let (line_start, line_end, is_test) = (
            nodes[index].line_start,
            nodes[index].line_end,
            nodes[index].is_test,
        );
        let target = &mut nodes[primary];
        target.line_start = target.line_start.min(line_start);
        target.line_end = target.line_end.max(line_end);
        target.is_test |= is_test;
        counts[primary] += 1;
    }
    for (index, count) in counts.iter().enumerate() {
        if *count > 1
            && let Some(extra) = nodes[index].extra.as_object_mut()
        {
            let previous = extra
                .get("merged_declarations")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(1) as usize;
            extra.insert(
                "merged_declarations".to_string(),
                serde_json::json!(previous + count - 1),
            );
        }
    }
    let mut index = 0;
    nodes.retain(|_| {
        let keep = merged[index].is_none();
        index += 1;
        keep
    });
    let mut seen_contains = std::collections::HashSet::new();
    edges.retain(|edge| {
        edge.kind != EdgeKind::Contains
            || seen_contains.insert((edge.source.clone(), edge.target.clone()))
    });
}

/// Points every CONTAINS edge at a container declared in this file.
///
/// A member of a type declared elsewhere (a Go method on a receiver from a
/// sibling file, a Rust `impl` for a foreign type, an out-of-line C++
/// `Widget::draw`, a Lua `M.f` on a module table) keeps its qualified name
/// `file::Type.member`, but `file::Type` is no node: the edge from it dangled,
/// and nothing in the graph contained the member. Such edges now start at
/// the File node.
fn contain_in_file(file_path: &str, nodes: &[ParsedNode], edges: &mut [ParsedEdge]) {
    let declared: std::collections::HashSet<String> = nodes.iter().map(qualified_name_of).collect();
    for edge in edges.iter_mut() {
        if edge.kind == EdgeKind::Contains
            && edge.source != file_path
            && !declared.contains(&edge.source)
        {
            edge.source = file_path.to_string();
        }
    }
}

impl Default for RustOwnedParser {
    fn default() -> Self {
        Self::new()
    }
}

fn ensure_parser(
    slot: &mut Option<tree_sitter::Parser>,
    init: fn() -> Option<tree_sitter::Parser>,
) {
    if slot.is_none() {
        *slot = init();
    }
}

fn parser_slot(
    slot: &mut Option<tree_sitter::Parser>,
    init: fn() -> Option<tree_sitter::Parser>,
) -> Option<&mut tree_sitter::Parser> {
    ensure_parser(slot, init);
    slot.as_mut()
}

pub fn parse_markdown(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    if python::looks_like_marimo_md(source) {
        let mut markdown_parser = new_markdown_parser();
        return python::parse_marimo_md_with_parser(
            file_path,
            source,
            markdown_parser.as_mut(),
            None,
        );
    }
    let mut parser = new_markdown_parser();
    markdown::parse_markdown_with_parser(file_path, source, parser.as_mut())
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum RustOwnedParseFileResult {
    Ok {
        file_path: String,
        nodes: Vec<Value>,
        edges: Vec<Value>,
        file_hash: String,
    },
    Error {
        file_path: String,
        reason_code: &'static str,
        error: String,
    },
    Unsupported {
        file_path: String,
        reason_code: &'static str,
        error: String,
    },
}

#[derive(Debug, Serialize)]
struct RustOwnedParseFilesCompactPayload {
    batch: Vec<Value>,
    errors: Vec<(String, String)>,
    results: Vec<RustOwnedParseFileResult>,
}

pub fn parse_rust_owned_files_compact_json(repo_root: &Path, file_paths: &[String]) -> String {
    let mut batch = Vec::new();
    let mut errors = Vec::new();
    let mut results = Vec::new();
    let mut parser = RustOwnedParser::new();
    for file_path in file_paths {
        let full_path = repo_root.join(file_path);
        let source = match std::fs::read(&full_path) {
            Ok(source) => source,
            Err(err) => {
                let error = err.to_string();
                errors.push((file_path.clone(), error.clone()));
                results.push(RustOwnedParseFileResult::Error {
                    file_path: file_path.clone(),
                    reason_code: "read_error",
                    error,
                });
                continue;
            }
        };
        if !rust_parser_owns_source(file_path, &source) {
            let error = "unsupported Rust parser path".to_string();
            errors.push((file_path.clone(), error.clone()));
            results.push(RustOwnedParseFileResult::Unsupported {
                file_path: file_path.clone(),
                reason_code: "unsupported_rust_parser_path",
                error,
            });
            continue;
        }
        let (nodes, edges) = parser.parse_file_in_repo(Some(repo_root), file_path, &source);
        let (nodes, edges) = parsed_compact_values(nodes, edges);
        let file_hash = sha256_hex(&source);
        batch.push(json!([file_path, &nodes, &edges, &file_hash]));
        results.push(RustOwnedParseFileResult::Ok {
            file_path: file_path.clone(),
            nodes,
            edges,
            file_hash,
        });
    }
    serde_json::to_string(&RustOwnedParseFilesCompactPayload {
        batch,
        errors,
        results,
    })
    .expect("serializing Rust-owned parser payload should not fail")
}

pub fn parse_rust_owned_file_compact_json(file_path: &str, source: &[u8]) -> String {
    let mut parser = RustOwnedParser::new();
    let (nodes, edges) = parser.parse_file_in_repo(None, file_path, source);
    parsed_compact_json(nodes, edges)
}

pub fn parse_terraform(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_terraform_parser();
    terraform::parse_terraform_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_python(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    python::parse_python(file_path, source, None)
}

pub fn parse_notebook(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    python::parse_notebook(file_path, source, None)
}

pub fn parse_rust(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_rust_parser();
    rust_lang::parse_rust_with_parser(file_path, source, parser.as_mut(), None)
}

pub fn parse_zig(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_zig_parser();
    zig::parse_zig_with_parser(file_path, source, parser.as_mut(), None)
}

pub fn parse_powershell(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    file_only::parse_file_only(file_path, source, "powershell")
}

pub fn parse_swift(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_swift_parser();
    swift::parse_swift_with_parser(file_path, source, parser.as_mut())
}

/// A `CALLS` edge to an assertion or mock API (`extra.test_api`), which
/// never makes its target "tested by" the calling test.
fn is_test_api_call(extra: &Value) -> bool {
    extra.get("test_api").and_then(Value::as_bool) == Some(true)
}

/// A call into an external package (`react::useState`, marked by the
/// JavaScript extractor): never a symbol of this repository.
fn is_external_call(extra: &Value) -> bool {
    extra.get("external").and_then(Value::as_bool) == Some(true)
}

/// `TESTED_BY target -> test` for every `CALLS test -> target` made by a
/// test node, except calls to assertion / mock APIs and external packages.
fn add_tested_by_edges(nodes: &[ParsedNode], edges: &mut Vec<ParsedEdge>) {
    let test_qnames = nodes
        .iter()
        .filter(|node| node.is_test)
        .map(|node| qualify(&node.file_path, &node.name, node.parent_name.as_deref()))
        .collect::<HashSet<_>>();
    let tested_by = edges
        .iter()
        .filter(|edge| {
            edge.kind == "CALLS"
                && test_qnames.contains(&edge.source)
                && !is_test_api_call(&edge.extra)
                && !is_external_call(&edge.extra)
        })
        .map(|edge| {
            ParsedEdge::new(
                crate::core::types::EdgeKind::TestedBy,
                edge.target.clone(),
                edge.source.clone(),
                edge.file_path.clone(),
                edge.line,
            )
        })
        .collect::<Vec<_>>();
    edges.extend(tested_by);
}

pub fn parse_bash(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_bash_parser();
    bash::parse_bash_with_parser(file_path, source, parser.as_mut(), None)
}

pub fn parse_go(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_go_parser();
    go::parse_go_with_parser(file_path, source, parser.as_mut(), None)
}

pub fn parse_java(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_java_parser();
    java::parse_java_with_parser(file_path, source, parser.as_mut(), None)
}

pub fn parse_ruby(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_ruby_parser();
    ruby::parse_ruby_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_csharp(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_csharp_parser();
    csharp::parse_csharp_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_php(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_php_parser();
    php::parse_php_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_kotlin(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_kotlin_parser();
    kotlin::parse_kotlin_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_scala(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_scala_parser();
    scala::parse_scala_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_dart(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_dart_parser();
    dart::parse_dart_with_parser(file_path, source, parser.as_mut(), None)
}

pub fn parse_lua(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_lua_parser();
    lua::parse_lua_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_elixir(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_elixir_parser();
    elixir::parse_elixir_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_gdscript(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_gdscript_parser();
    gdscript::parse_gdscript_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_r(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_r_parser();
    r::parse_r_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_julia(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_julia_parser();
    julia::parse_julia_with_parser(file_path, source, parser.as_mut(), None)
}

pub fn parse_perl(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_perl_parser();
    perl::parse_perl_with_parser(file_path, source, parser.as_mut())
}

pub fn parse_c(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_c_parser();
    c_like::parse_c_with_parser(file_path, source, parser.as_mut(), None)
}

pub fn parse_cpp(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_cpp_parser();
    c_like::parse_cpp_with_parser(file_path, source, parser.as_mut(), None)
}

pub fn parse_objc(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    let mut parser = new_objc_parser();
    c_like::parse_objc_with_parser(file_path, source, parser.as_mut(), None)
}

pub(super) fn resolve_rust_call_targets(
    nodes: &[ParsedNode],
    edges: Vec<ParsedEdge>,
    file_path: &str,
) -> Vec<ParsedEdge> {
    let mut symbols = HashMap::<String, Vec<(Option<String>, String)>>::new();
    // JavaScript object-literal containers (`const api = { get() {} }`):
    // their members are reachable only as `api.get`, never by a bare name.
    let object_owners = nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Class && node.extra["type_role"] == "object")
        .map(|node| match node.parent_name.as_deref() {
            Some(parent) => format!("{parent}.{}", node.name),
            None => node.name.clone(),
        })
        .collect::<HashSet<_>>();
    for node in nodes {
        if !matches!(
            node.kind,
            NodeKind::Function
                | NodeKind::Class
                | NodeKind::Type
                | NodeKind::Test
                | NodeKind::DocSection
        ) {
            continue;
        }
        symbols.entry(node.name.clone()).or_default().push((
            node.parent_name.clone(),
            qualify(file_path, &node.name, node.parent_name.as_deref()),
        ));
    }
    edges
        .into_iter()
        .map(|mut edge| {
            // A member call whose receiver the extractor could not type
            // (`res.json()`) must not bind to a same-named declaration, nor
            // may a call into an external package (`react::render`), nor one
            // on a receiver typed by a class of another file (`store:
            // GraphStore`), which resolution across files binds by type, nor
            // one on an imported module (`receiver`: `query.get_impact()`).
            if matches!(edge.kind, EdgeKind::Calls | EdgeKind::References)
                && edge.extra["receiver_unknown"] != true
                && edge.extra.get("receiver_type").is_none()
                && edge.extra.get("receiver").is_none()
                && !is_external_call(&edge.extra)
                && let Some(target) = resolve_same_file_call_target(
                    file_path,
                    &edge.source,
                    &edge.target,
                    &symbols,
                    &object_owners,
                )
            {
                edge.target = target;
            }
            edge
        })
        .collect()
}

fn resolve_same_file_call_target(
    file_path: &str,
    caller: &str,
    target: &str,
    symbols: &HashMap<String, Vec<(Option<String>, String)>>,
    object_owners: &HashSet<String>,
) -> Option<String> {
    if let Some(resolved) = resolve_type_scoped_call(file_path, target, symbols) {
        return Some(resolved);
    }
    let name = same_file_unqualified_name(file_path, target)?;
    let candidates = symbols.get(name)?;
    // A declaration local to the caller (`def b(): def helper()`) shadows
    // every other `helper` in the file.
    if let Some(own) = caller
        .strip_prefix(file_path)
        .and_then(|rest| rest.strip_prefix("::"))
        && let Some((_, qualified)) = candidates
            .iter()
            .find(|(parent, _)| parent.as_deref() == Some(own))
    {
        return Some(qualified.clone());
    }
    let top_level = candidates.iter().find(|(parent, _)| parent.is_none());
    let methods = candidates
        .iter()
        .filter(|(parent, _)| {
            parent
                .as_deref()
                .is_some_and(|parent| !object_owners.contains(parent))
        })
        .collect::<Vec<_>>();
    if target.contains("::") {
        // Keep `file::helper` for a real top-level symbol. Rewrite `file::find`
        // when `find` is only a method (JS used to qualify methods as top-level).
        if top_level.is_some() {
            return None;
        }
        return pick_method_for_caller(file_path, caller, &methods);
    }
    if let Some((_, qualified)) = top_level {
        return Some(qualified.clone());
    }
    pick_method_for_caller(file_path, caller, &methods)
}

/// Rewrites `Type::method` (a receiver bound to a same-file type) to the
/// method's QN. `Type` may be a dotted owner path (`Outer.Inner::m`) when its
/// root segment is a same-file top-level declaration; anything else with a
/// dot or a slash is a file path (`lib/util.ts::m`) and is left alone.
fn resolve_type_scoped_call(
    file_path: &str,
    target: &str,
    symbols: &HashMap<String, Vec<(Option<String>, String)>>,
) -> Option<String> {
    if target.starts_with(file_path) {
        return None;
    }
    let (type_name, method) = target.rsplit_once("::")?;
    if type_name.is_empty()
        || method.is_empty()
        || type_name.contains("::")
        || type_name.contains('/')
    {
        return None;
    }
    if let Some((root, _)) = type_name.split_once('.') {
        let root_is_local_container = symbols
            .get(root)
            .is_some_and(|candidates| candidates.iter().any(|(parent, _)| parent.is_none()));
        if !root_is_local_container {
            return None;
        }
    }
    let candidates = symbols.get(method)?;
    if let Some((_, qualified)) = candidates
        .iter()
        .find(|(parent, _)| parent.as_deref() == Some(type_name))
    {
        return Some(qualified.clone());
    }
    // A bare type bound inside a namespace (`new Inner()` in `Outer`) owns the
    // method as `Outer.Inner`; accept a unique owner ending in `.Type`.
    let suffix = format!(".{type_name}");
    let mut nested = candidates.iter().filter(|(parent, _)| {
        parent
            .as_deref()
            .is_some_and(|parent| parent.ends_with(&suffix))
    });
    match (nested.next(), nested.next()) {
        (Some((_, qualified)), None) => Some(qualified.clone()),
        _ => None,
    }
}

fn pick_method_for_caller(
    file_path: &str,
    caller: &str,
    methods: &[&(Option<String>, String)],
) -> Option<String> {
    // Nearest owner first: `Outer.Inner.run` tries `Outer.Inner`, then `Outer`.
    for parent in caller_scopes(file_path, caller) {
        if let Some((_, qualified)) = methods
            .iter()
            .find(|(candidate_parent, _)| candidate_parent.as_deref() == Some(parent))
        {
            return Some(qualified.clone());
        }
    }
    methods.first().map(|(_, qualified)| qualified.clone())
}

/// Enclosing scopes of `caller`, innermost first: `Outer.Inner.m` yields
/// `Outer.Inner` then `Outer`.
fn caller_scopes<'a>(file_path: &str, caller: &'a str) -> Vec<&'a str> {
    let Some(rest) = caller
        .strip_prefix(file_path)
        .and_then(|rest| rest.strip_prefix("::"))
    else {
        return Vec::new();
    };
    let mut scopes = Vec::new();
    let mut end = rest.len();
    while let Some(dot) = rest[..end].rfind('.') {
        if dot > 0 {
            scopes.push(&rest[..dot]);
        }
        end = dot;
    }
    scopes
}

fn same_file_unqualified_name<'a>(file_path: &str, target: &'a str) -> Option<&'a str> {
    if !target.contains("::") {
        return Some(target);
    }
    let rest = target.strip_prefix(file_path)?.strip_prefix("::")?;
    if rest.contains('.') {
        return None;
    }
    Some(rest)
}

pub(super) fn qualify(file_path: &str, name: &str, parent_name: Option<&str>) -> String {
    parent_name
        .filter(|parent| !parent.is_empty())
        .map(|parent| format!("{file_path}::{parent}.{name}"))
        .unwrap_or_else(|| format!("{file_path}::{name}"))
}

fn is_test_function(
    name: &str,
    file_path: &str,
    node: tree_sitter::Node<'_>,
    source: &[u8],
) -> bool {
    starts_with_ascii_ignore_case(name, "test")
        || contains_ascii_ignore_case(file_path, "/test/")
        || contains_ascii_ignore_case(file_path, "/tests/")
        || has_rust_test_attribute(node, source)
}

fn rust_node_with_leading_attributes(
    node: tree_sitter::Node<'_>,
) -> impl Iterator<Item = tree_sitter::Node<'_>> {
    let mut attrs = Vec::new();
    let mut current = node.prev_sibling();
    while let Some(sibling) = current {
        if matches!(sibling.kind(), "attribute_item" | "inner_attribute_item") {
            attrs.push(sibling);
            current = sibling.prev_sibling();
            continue;
        }
        break;
    }
    attrs.reverse();
    attrs.into_iter().chain(std::iter::once(node))
}

/// A Rust test: a function with a test attribute (`#[test]`,
/// `#[tokio::test]`, ...). Neither a `test` name prefix (`test_node_json`)
/// nor a `tests/` path makes one: the helpers and test doubles there are
/// test code, not tests.
pub(super) fn has_rust_test_attribute(node: tree_sitter::Node<'_>, source: &[u8]) -> bool {
    for candidate in rust_node_with_leading_attributes(node) {
        if matches!(candidate.kind(), "attribute_item" | "inner_attribute_item")
            && rust_attribute_marks_test(&node_text(candidate, source))
        {
            return true;
        }
        let mut cursor = candidate.walk();
        if candidate
            .children(&mut cursor)
            .filter(|child| matches!(child.kind(), "attribute_item" | "inner_attribute_item"))
            .any(|child| rust_attribute_marks_test(&node_text(child, source)))
        {
            return true;
        }
    }
    false
}

/// Whether an attribute makes the item it sits on test code: a test-harness
/// attribute whose path ends in `test` (`#[test]`, `#[tokio::test]`) or names
/// a test macro (`#[rstest]`, `#[test_case(1)]`, `#[wasm_bindgen_test]`,
/// `#[quickcheck]`), or a `cfg` that holds only under test (`#[cfg(test)]`,
/// `#[cfg(all(test, ...))]`). Mentioning `test` anywhere else
/// (`#[cfg(not(test))]`, `#[cfg_attr(test, ...)]`, a doc string) does not.
fn rust_attribute_marks_test(text: &str) -> bool {
    let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
    let Some(inner) = compact
        .strip_prefix("#!")
        .or_else(|| compact.strip_prefix('#'))
        .and_then(|rest| rest.strip_prefix('['))
        .and_then(|rest| rest.strip_suffix(']'))
    else {
        return false;
    };
    let path = inner.split(['(', '=']).next().unwrap_or_default();
    if path == "cfg" {
        return inner
            .strip_prefix("cfg(")
            .and_then(|rest| rest.strip_suffix(')'))
            .is_some_and(rust_lang::modules::cfg_implies_test);
    }
    let last = path.rsplit("::").next().unwrap_or(path);
    last == "test"
        || last.starts_with("test_")
        || last.ends_with("_test")
        || matches!(last, "rstest" | "quickcheck" | "proptest")
}

fn parsed_compact_json(nodes: Vec<ParsedNode>, edges: Vec<ParsedEdge>) -> String {
    let (compact_nodes, compact_edges) = parsed_compact_values(nodes, edges);
    json!([compact_nodes, compact_edges]).to_string()
}

fn parsed_compact_values(
    nodes: Vec<ParsedNode>,
    edges: Vec<ParsedEdge>,
) -> (Vec<Value>, Vec<Value>) {
    let compact_nodes = nodes
        .into_iter()
        .map(|node| {
            json!([
                node.kind,
                node.name,
                node.file_path,
                node.line_start,
                node.line_end,
                node.language,
                node.parent_name,
                node.params,
                node.return_type,
                node.modifiers,
                node.is_test,
                node.extra,
            ])
        })
        .collect::<Vec<_>>();
    let compact_edges = edges
        .into_iter()
        .map(|edge| {
            json!([
                edge.kind,
                edge.source,
                edge.target,
                edge.file_path,
                edge.line,
                edge.extra,
            ])
        })
        .collect::<Vec<_>>();
    (compact_nodes, compact_edges)
}

pub fn parse_rust_owned_file(file_path: &str, source: &[u8]) -> (Vec<ParsedNode>, Vec<ParsedEdge>) {
    match rust_owned_path_kind_for_source(file_path, source) {
        RustOwnedPathKind::Markdown => parse_markdown(file_path, source),
        RustOwnedPathKind::Terraform => parse_terraform(file_path, source),
        RustOwnedPathKind::Rust => parse_rust(file_path, source),
        RustOwnedPathKind::Python => parse_python(file_path, source),
        RustOwnedPathKind::Notebook => parse_notebook(file_path, source),
        RustOwnedPathKind::JavaScript => {
            js_like::parse_javascript_like(file_path, source, "javascript")
        }
        RustOwnedPathKind::TypeScript => {
            js_like::parse_javascript_like(file_path, source, "typescript")
        }
        RustOwnedPathKind::Tsx => js_like::parse_javascript_like(file_path, source, "tsx"),
        RustOwnedPathKind::Bash => parse_bash(file_path, source),
        RustOwnedPathKind::Go => parse_go(file_path, source),
        RustOwnedPathKind::Java => parse_java(file_path, source),
        RustOwnedPathKind::Ruby => parse_ruby(file_path, source),
        RustOwnedPathKind::CSharp => parse_csharp(file_path, source),
        RustOwnedPathKind::Php => parse_php(file_path, source),
        RustOwnedPathKind::Kotlin => parse_kotlin(file_path, source),
        RustOwnedPathKind::Scala => parse_scala(file_path, source),
        RustOwnedPathKind::Dart => parse_dart(file_path, source),
        RustOwnedPathKind::Lua => parse_lua(file_path, source),
        RustOwnedPathKind::C => parse_c(file_path, source),
        RustOwnedPathKind::Cpp => parse_cpp(file_path, source),
        RustOwnedPathKind::ObjC => parse_objc(file_path, source),
        RustOwnedPathKind::Elixir => parse_elixir(file_path, source),
        RustOwnedPathKind::Gdscript => parse_gdscript(file_path, source),
        RustOwnedPathKind::R => parse_r(file_path, source),
        RustOwnedPathKind::Julia => parse_julia(file_path, source),
        RustOwnedPathKind::Perl => parse_perl(file_path, source),
        RustOwnedPathKind::Vue => parse_vue(file_path, source),
        RustOwnedPathKind::Svelte => parse_svelte(file_path, source),
        RustOwnedPathKind::Zig => parse_zig(file_path, source),
        RustOwnedPathKind::PowerShell => parse_powershell(file_path, source),
        RustOwnedPathKind::Swift => parse_swift(file_path, source),
        RustOwnedPathKind::Unsupported => (Vec::new(), Vec::new()),
    }
}

pub fn rust_parser_owns_path(file_path: &str) -> bool {
    rust_owned_path_kind(file_path) != RustOwnedPathKind::Unsupported
}

pub fn rust_parser_owns_source(file_path: &str, source: &[u8]) -> bool {
    rust_owned_path_kind_for_source(file_path, source) != RustOwnedPathKind::Unsupported
}

#[cfg(test)]
mod parser_core_tests {
    #[cfg(feature = "lang-rust")]
    use super::{has_rust_test_attribute, new_rust_parser, rust_node_with_leading_attributes};

    #[cfg(feature = "lang-markdown")]
    #[test]
    fn test_parse_file_in_repo_dispatches_markdown_by_path() {
        let mut parser = super::RustOwnedParser::new();
        let (nodes, edges) = parser.parse_file_in_repo(
            Some(std::path::Path::new("/repo")),
            "docs/design.md",
            b"# Design\n\nBody\n",
        );

        assert!(
            nodes
                .iter()
                .any(|node| node.kind == "DocSection" && node.name == "design")
        );
        assert!(edges.iter().any(|edge| edge.kind == "CONTAINS"));
    }

    #[cfg(feature = "lang-rust")]
    #[test]
    fn test_has_rust_test_attribute_reads_leading_attribute_sibling() {
        let source = b"#[test]\nfn test_example() {}\n";
        let mut parser = new_rust_parser().expect("rust grammar should load");
        let tree = parser.parse(source, None).expect("source should parse");
        let root = tree.root_node();
        let mut cursor = root.walk();
        let function = root
            .named_children(&mut cursor)
            .find(|node| node.kind() == "function_item")
            .expect("function item should exist");
        let candidates = rust_node_with_leading_attributes(function).collect::<Vec<_>>();

        assert_eq!(candidates[0].kind(), "attribute_item");
        assert_eq!(candidates[1].kind(), "function_item");
        assert!(has_rust_test_attribute(function, source));
    }

    fn assert_shared_file_path(nodes: &[super::ParsedNode], edges: &[super::ParsedEdge]) {
        let first = nodes
            .first()
            .expect("parse should emit a file node")
            .file_path
            .clone();
        assert!(
            nodes
                .iter()
                .all(|node| super::FilePath::ptr_eq(&node.file_path, &first))
        );
        assert!(
            edges
                .iter()
                .all(|edge| super::FilePath::ptr_eq(&edge.file_path, &first))
        );
    }

    #[test]
    fn python_nodes_and_edges_share_one_file_path() {
        let (nodes, edges) = super::parse_python(
            "pkg/app.py",
            b"def foo():\n    bar()\n\ndef bar():\n    return 1\n",
        );
        assert!(nodes.len() >= 2);
        assert!(!edges.is_empty());
        assert_shared_file_path(&nodes, &edges);
        assert!(nodes[0].file_path == "pkg/app.py");
    }

    #[cfg(feature = "lang-vue")]
    #[test]
    fn vue_script_nodes_share_the_sfc_file_path() {
        let (nodes, edges) = super::parse_vue(
            "src/Widget.vue",
            b"<script>\nexport function greet() {\n  helper()\n}\nfunction helper() {}\n</script>\n<template><div /></template>\n",
        );
        assert!(nodes.iter().any(|node| node.kind == "Function"));
        assert_shared_file_path(&nodes, &edges);
    }
}

/// Whether two Python snippets are the same code: their syntax trees are
/// equal once docstrings are dropped, so comments, docstrings, and layout
/// (line breaks, redundant parentheses, trailing commas) do not count.
/// `None` when either side does not parse on its own. Both sides are
/// dedented first, so a method span compares too.
pub fn python_same_code(before: &str, after: &str) -> Option<bool> {
    use ruff_python_ast::Mod;
    use ruff_python_ast::comparable::ComparableMod;
    let parse = |text: &str| -> Option<Mod> {
        let mut module = ruff_python_parser::parse_module(&dedent(text))
            .ok()?
            .into_syntax();
        strip_docstrings(&mut module.body);
        Some(Mod::Module(module))
    };
    let (before, after) = (parse(before)?, parse(after)?);
    Some(ComparableMod::from(&before) == ComparableMod::from(&after))
}

/// Drops the docstring that opens `body` and every function or class body
/// nested in it.
fn strip_docstrings(body: &mut thin_vec::ThinVec<ruff_python_ast::Stmt>) {
    use ruff_python_ast::{Expr, Stmt};
    if let Some(Stmt::Expr(first)) = body.first()
        && matches!(*first.value, Expr::StringLiteral(_))
    {
        body.remove(0);
    }
    for stmt in body.iter_mut() {
        match stmt {
            Stmt::FunctionDef(def) => strip_docstrings(&mut def.body),
            Stmt::ClassDef(class) => strip_docstrings(&mut class.body),
            _ => {}
        }
    }
}

/// `text` with the indentation its non-blank lines share removed.
fn dedent(text: &str) -> String {
    let indent = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    text.lines()
        .map(|line| line.get(indent..).unwrap_or(line.trim_start()))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
#[path = "core_tests/mod.rs"]
mod tests;
