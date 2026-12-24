use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct GrammarSpec {
    language: &'static str,
    symbol: &'static str,
    required_paths: &'static [&'static str],
    parser_subdirectory: Option<&'static str>,
}

const MARKDOWN: GrammarSpec = GrammarSpec {
    language: "markdown",
    symbol: "markdown",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: None,
};

const TERRAFORM: GrammarSpec = GrammarSpec {
    language: "terraform",
    symbol: "terraform",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: None,
};

const RUST: GrammarSpec = GrammarSpec {
    language: "rust",
    symbol: "rust",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: None,
};

const JAVASCRIPT: GrammarSpec = GrammarSpec {
    language: "javascript",
    symbol: "javascript",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: None,
};

const TYPESCRIPT: GrammarSpec = GrammarSpec {
    language: "typescript",
    symbol: "typescript",
    required_paths: &[
        "typescript/src/parser.c",
        "typescript/src/scanner.c",
        "typescript/src/tree_sitter/alloc.h",
        "typescript/src/tree_sitter/array.h",
        "typescript/src/tree_sitter/parser.h",
        "common/scanner.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: Some("typescript"),
};

const TSX: GrammarSpec = GrammarSpec {
    language: "tsx",
    symbol: "tsx",
    required_paths: &[
        "tsx/src/parser.c",
        "tsx/src/scanner.c",
        "tsx/src/tree_sitter/alloc.h",
        "tsx/src/tree_sitter/array.h",
        "tsx/src/tree_sitter/parser.h",
        "common/scanner.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: Some("tsx"),
};

const BASH: GrammarSpec = GrammarSpec {
    language: "bash",
    symbol: "bash",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/parser.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: None,
};

const GO: GrammarSpec = GrammarSpec {
    language: "go",
    symbol: "go",
    required_paths: &[
        "src/parser.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: None,
};

const JAVA: GrammarSpec = GrammarSpec {
    language: "java",
    symbol: "java",
    required_paths: &[
        "src/parser.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: None,
};

const RUBY: GrammarSpec = GrammarSpec {
    language: "ruby",
    symbol: "ruby",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: None,
};

const CSHARP: GrammarSpec = GrammarSpec {
    language: "csharp",
    symbol: "c_sharp",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: None,
};

const PHP: GrammarSpec = GrammarSpec {
    language: "php",
    symbol: "php",
    required_paths: &[
        "php/src/parser.c",
        "php/src/scanner.c",
        "php/src/tree_sitter/alloc.h",
        "php/src/tree_sitter/array.h",
        "php/src/tree_sitter/parser.h",
        "common/scanner.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: Some("php"),
};

const KOTLIN: GrammarSpec = GrammarSpec {
    language: "kotlin",
    symbol: "kotlin",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/binding.c",
    ],
    parser_subdirectory: None,
};

const SCALA: GrammarSpec = GrammarSpec {
    language: "scala",
    symbol: "scala",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/tree_sitter_scala/binding.c",
    ],
    parser_subdirectory: None,
};

const DART: GrammarSpec = GrammarSpec {
    language: "dart",
    symbol: "dart",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/tree_sitter_dart/binding.c",
    ],
    parser_subdirectory: None,
};

const LUA: GrammarSpec = GrammarSpec {
    language: "lua",
    symbol: "lua",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/tree_sitter_lua/binding.c",
    ],
    parser_subdirectory: None,
};

const C: GrammarSpec = GrammarSpec {
    language: "c",
    symbol: "c",
    required_paths: &[
        "src/parser.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/tree_sitter_c/binding.c",
    ],
    parser_subdirectory: None,
};

const CPP: GrammarSpec = GrammarSpec {
    language: "cpp",
    symbol: "cpp",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/tree_sitter_cpp/binding.c",
    ],
    parser_subdirectory: None,
};

const OBJC: GrammarSpec = GrammarSpec {
    language: "objc",
    symbol: "objc",
    required_paths: &[
        "src/parser.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/tree_sitter_objc/binding.c",
    ],
    parser_subdirectory: None,
};

const ELIXIR: GrammarSpec = GrammarSpec {
    language: "elixir",
    symbol: "elixir",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/tree_sitter_elixir/binding.c",
    ],
    parser_subdirectory: None,
};

const GDSCRIPT: GrammarSpec = GrammarSpec {
    language: "gdscript",
    symbol: "gdscript",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/tree_sitter_gdscript/binding.c",
    ],
    parser_subdirectory: None,
};

const R: GrammarSpec = GrammarSpec {
    language: "r",
    symbol: "r",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/tree_sitter_r/binding.c",
    ],
    parser_subdirectory: None,
};

const JULIA: GrammarSpec = GrammarSpec {
    language: "julia",
    symbol: "julia",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "bindings/python/tree_sitter_julia/binding.c",
    ],
    parser_subdirectory: None,
};

const PERL: GrammarSpec = GrammarSpec {
    language: "perl",
    symbol: "perl",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
        "src/bsearch.h",
        "src/tsp_intuit_keywords.h",
        "src/tsp_intuit_more.h",
        "src/tsp_intuit_readline.h",
        "src/tsp_keywords.h",
        "src/tsp_quote_closer.h",
        "src/tsp_unicode.h",
    ],
    parser_subdirectory: None,
};

const VUE: GrammarSpec = GrammarSpec {
    language: "vue",
    symbol: "vue",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tag.h",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
    ],
    parser_subdirectory: None,
};

const SVELTE: GrammarSpec = GrammarSpec {
    language: "svelte",
    symbol: "svelte",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/allocator.h",
        "src/ekstring.h",
        "src/tag.h",
        "src/tree_sitter/parser.h",
        "src/uthash.h",
        "src/vc_vector.h",
    ],
    parser_subdirectory: None,
};

const ZIG: GrammarSpec = GrammarSpec {
    language: "zig",
    symbol: "zig",
    required_paths: &[
        "src/parser.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
    ],
    parser_subdirectory: None,
};

const SWIFT: GrammarSpec = GrammarSpec {
    language: "swift",
    symbol: "swift",
    required_paths: &[
        "src/parser.c",
        "src/scanner.c",
        "src/tree_sitter/alloc.h",
        "src/tree_sitter/array.h",
        "src/tree_sitter/parser.h",
    ],
    parser_subdirectory: None,
};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("dagayn-grammars must live under crates/")
        .to_path_buf();

    println!("cargo:rerun-if-changed=build.rs");
    println!(
        "cargo:rerun-if-changed={}",
        repo_root.join("dagayn/vendor_grammars.py").display()
    );
    // Local grammar patches and the parsers generated from them.
    println!(
        "cargo:rerun-if-changed={}",
        repo_root.join("vendor").display()
    );

    let all_grammars: [&GrammarSpec; 28] = [
        &MARKDOWN,
        &TERRAFORM,
        &RUST,
        &JAVASCRIPT,
        &TYPESCRIPT,
        &TSX,
        &BASH,
        &GO,
        &JAVA,
        &RUBY,
        &CSHARP,
        &PHP,
        &KOTLIN,
        &SCALA,
        &DART,
        &LUA,
        &C,
        &CPP,
        &OBJC,
        &ELIXIR,
        &GDSCRIPT,
        &R,
        &JULIA,
        &PERL,
        &VUE,
        &SVELTE,
        &ZIG,
        &SWIFT,
    ];
    // Each grammar compiles only when its `lang-<language>` feature is on;
    // the default `all-languages` feature enables every one.
    let grammars = all_grammars
        .into_iter()
        .filter(|spec| feature_enabled(spec));
    // Staging may run Python or download a source, and bash reads headers
    // staged with the JavaScript grammar, so sources are prepared in order.
    // Compiling the C sources is independent per grammar and dominates the
    // build, so it runs in parallel.
    let staged: Vec<(&GrammarSpec, PathBuf)> = grammars
        .map(|spec| {
            if spec.language == "bash" && !feature_enabled(&JAVASCRIPT) {
                // Stage (not compile) JavaScript for the headers bash includes.
                stage_grammar(&repo_root, &JAVASCRIPT);
            }
            (spec, stage_grammar(&repo_root, spec))
        })
        .collect();
    std::thread::scope(|scope| {
        for (spec, source_dir) in &staged {
            let repo_root = &repo_root;
            scope.spawn(move || compile_grammar(repo_root, spec, source_dir));
        }
    });
}

/// Whether the grammar's `lang-<language>` Cargo feature is enabled.
fn feature_enabled(spec: &GrammarSpec) -> bool {
    env::var_os(format!(
        "CARGO_FEATURE_LANG_{}",
        spec.language.to_ascii_uppercase()
    ))
    .is_some()
}

/// Makes the grammar's pinned source available and returns its directory.
///
/// Returns the packaged copy (`dagayn/_vendor_grammars/<language>`) once it
/// is staged: grammars sharing one upstream repository (TypeScript and TSX)
/// share its cache directory, and staging the later one may replace what the
/// earlier one staged there before the parallel compile reads it.
fn stage_grammar(repo_root: &Path, spec: &GrammarSpec) -> PathBuf {
    let source_dir = ensure_source_dir(repo_root, spec);
    stage_packaged_source(repo_root, spec, &source_dir);
    let packaged = repo_root
        .join("dagayn")
        .join("_vendor_grammars")
        .join(spec.language);
    let source_dir = if is_ready(&packaged, spec) {
        packaged
    } else {
        source_dir
    };
    for required in spec.required_paths {
        println!(
            "cargo:rerun-if-changed={}",
            source_dir.join(required).display()
        );
    }
    source_dir
}

fn compile_grammar(repo_root: &Path, spec: &GrammarSpec, source_dir: &Path) {
    let parser_root = spec
        .parser_subdirectory
        .map(|subdir| source_dir.join(subdir))
        .unwrap_or_else(|| source_dir.to_path_buf());
    let src_dir = parser_root.join("src");
    let mut build = cc::Build::new();
    build
        .include(&src_dir)
        .include(src_dir.join("tree_sitter"))
        .file(src_dir.join("parser.c"))
        .warnings(false)
        .flag_if_supported("-Wno-unused-parameter")
        .flag_if_supported("-Wno-unused-but-set-variable");
    let scanner = src_dir.join("scanner.c");
    if scanner.exists() {
        build.file(scanner);
    }
    if spec.language == "bash" {
        // tree-sitter-bash's scanner includes generic tree_sitter helper
        // headers that are staged with the earlier JavaScript grammar.
        build.include(
            repo_root
                .join("dagayn")
                .join("_vendor_grammars")
                .join("javascript")
                .join("src"),
        );
    }
    build.compile(&format!("dagayn_tree_sitter_{}", spec.symbol));
}

fn stage_packaged_source(repo_root: &Path, spec: &GrammarSpec, source_dir: &Path) {
    let packaged = repo_root
        .join("dagayn")
        .join("_vendor_grammars")
        .join(spec.language);
    if same_path(source_dir, &packaged) {
        return;
    }
    if is_ready(&packaged, spec) && source_marker(&packaged) == source_marker(source_dir) {
        return;
    }
    if packaged.exists() {
        fs::remove_dir_all(&packaged).unwrap_or_else(|err| {
            panic!(
                "failed to clear packaged {} grammar source at {}: {err}",
                spec.language,
                packaged.display()
            )
        });
    }
    for required in spec.required_paths {
        let source = source_dir.join(required);
        let target = packaged.join(required);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|err| {
                panic!(
                    "failed to create packaged {} grammar directory {}: {err}",
                    spec.language,
                    parent.display()
                )
            });
        }
        fs::copy(&source, &target).unwrap_or_else(|err| {
            panic!(
                "failed to stage packaged {} grammar file {} -> {}: {err}",
                spec.language,
                source.display(),
                target.display()
            )
        });
    }
    let marker = source_dir.join(SOURCE_MARKER);
    if marker.exists() {
        fs::copy(&marker, packaged.join(SOURCE_MARKER)).unwrap_or_else(|err| {
            panic!(
                "failed to stage packaged {} grammar marker {}: {err}",
                spec.language,
                marker.display()
            )
        });
    }
}

/// `dagayn.vendor_grammars` writes the pin (and patch digest) a prepared
/// source came from to this file.
const SOURCE_MARKER: &str = ".dagayn-source";

fn source_marker(dir: &Path) -> Option<String> {
    fs::read_to_string(dir.join(SOURCE_MARKER))
        .ok()
        .map(|marker| marker.trim().to_string())
}

fn same_path(left: &Path, right: &Path) -> bool {
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

/// Asks `dagayn.vendor_grammars` for the pinned source. It returns the
/// packaged copy only while that copy's marker names the current pin and
/// patches, so a copy staged from an older pin is replaced.
fn ensure_source_dir(repo_root: &Path, spec: &GrammarSpec) -> PathBuf {
    let script = format!(
        "from dagayn.vendor_grammars import ensure_vendor_grammar_source; print(ensure_vendor_grammar_source({:?}))",
        spec.language
    );
    let mut errors = Vec::new();
    let candidates = env::var("PYTHON")
        .ok()
        .into_iter()
        .chain(["python3".to_string(), "python".to_string()]);
    for candidate in candidates {
        let output = Command::new(&candidate)
            .arg("-c")
            .arg(&script)
            .current_dir(repo_root)
            .env("PYTHONPATH", repo_root)
            .output();
        match output {
            Ok(output) if output.status.success() => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let Some(path) = stdout
                    .lines()
                    .last()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                else {
                    errors.push(format!("{candidate}: empty stdout"));
                    continue;
                };
                let source_dir = PathBuf::from(path);
                if is_ready(&source_dir, spec) {
                    return source_dir;
                }
                errors.push(format!("{candidate}: incomplete grammar source at {path}"));
            }
            Ok(output) => {
                let stderr = String::from_utf8_lossy(&output.stderr);
                errors.push(format!(
                    "{candidate}: exited with {}: {}",
                    output.status,
                    stderr.trim()
                ));
            }
            Err(err) => errors.push(format!("{candidate}: {err}")),
        }
    }

    panic!(
        "failed to prepare pinned {} grammar source via dagayn.vendor_grammars: {}",
        spec.language,
        errors.join("; ")
    );
}

fn is_ready(path: &Path, spec: &GrammarSpec) -> bool {
    path.exists()
        && spec
            .required_paths
            .iter()
            .all(|required| path.join(required).exists())
}
