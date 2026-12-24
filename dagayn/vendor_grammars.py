from __future__ import annotations

import gzip
import hashlib
import json
import os
import shutil
import sys
import tarfile
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable
from urllib.request import Request, urlopen


def _generate_binding_c(language: str) -> str:
    sym = f"tree_sitter_{language}"
    init = f"PyInit_{language}"
    return f"""#define PY_SSIZE_T_CLEAN
#include <Python.h>

typedef struct TSLanguage TSLanguage;

const TSLanguage *{sym}(void);

static PyObject *language(PyObject *self, PyObject *args) {{
    (void)self;
    (void)args;
    return PyCapsule_New(
        (void *){sym}(),
        "tree_sitter.Language",
        NULL
    );
}}

static PyMethodDef methods[] = {{
    {{"language", language, METH_NOARGS, "Return the tree-sitter Language capsule."}},
    {{NULL, NULL, 0, NULL}},
}};

static struct PyModuleDef module = {{
    PyModuleDef_HEAD_INIT,
    "{language}",
    NULL,
    -1,
    methods,
}};

PyMODINIT_FUNC {init}(void) {{
    return PyModule_Create(&module);
}}
"""


@dataclass(frozen=True)
class GrammarSpec:
    language: str
    owner: str
    repo: str
    commit: str
    required_paths: tuple[str, ...]
    inject_python_binding: bool = False
    source_subdirectory: str | None = None
    parser_subdirectory: str | None = None
    archive_url_override: str | None = None
    cache_dir_override: str | None = None

    @property
    def archive_url(self) -> str:
        if self.archive_url_override:
            return self.archive_url_override
        return f"https://codeload.github.com/{self.owner}/{self.repo}/tar.gz/{self.commit}"

    @property
    def cache_dir_name(self) -> str:
        name = self.cache_dir_override or f"{self.repo}-{self.commit}"
        if digest := grammar_patch_digest(self.language):
            name = f"{name}-patched-{digest[:12]}"
        return name


GRAMMAR_SPECS: dict[str, GrammarSpec] = {
    "markdown": GrammarSpec(
        language="markdown",
        owner="manji-0",
        repo="tree-sitter-markdown",
        commit="13a2b8bb44965b75ddba5e70f16411c18e6f09fe",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
        source_subdirectory="vendor/tree-sitter-markdown/tree-sitter-markdown",
    ),
    "terraform": GrammarSpec(
        language="terraform",
        owner="manji-0",
        repo="tree-sitter-terraform",
        commit="5d417e03e80efb2e5cf73c3750cf839de4e08479",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
    ),
    "rust": GrammarSpec(
        language="rust",
        owner="tree-sitter",
        repo="tree-sitter-rust",
        commit="77a3747266f4d621d0757825e6b11edcbf991ca5",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
    ),
    "javascript": GrammarSpec(
        language="javascript",
        owner="tree-sitter",
        repo="tree-sitter-javascript",
        commit="58404d8cf191d69f2674a8fd507bd5776f46cb11",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
    ),
    "typescript": GrammarSpec(
        language="typescript",
        owner="tree-sitter",
        repo="tree-sitter-typescript",
        commit="75b3874edb2dc714fb1fd77a32013d0f8699989f",
        required_paths=(
            "typescript/src/parser.c",
            "typescript/src/scanner.c",
            "typescript/src/tree_sitter/alloc.h",
            "typescript/src/tree_sitter/array.h",
            "typescript/src/tree_sitter/parser.h",
            "common/scanner.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
        parser_subdirectory="typescript",
    ),
    "tsx": GrammarSpec(
        language="tsx",
        owner="tree-sitter",
        repo="tree-sitter-typescript",
        commit="75b3874edb2dc714fb1fd77a32013d0f8699989f",
        required_paths=(
            "tsx/src/parser.c",
            "tsx/src/scanner.c",
            "tsx/src/tree_sitter/alloc.h",
            "tsx/src/tree_sitter/array.h",
            "tsx/src/tree_sitter/parser.h",
            "common/scanner.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
        parser_subdirectory="tsx",
    ),
    "bash": GrammarSpec(
        language="bash",
        owner="tree-sitter",
        repo="tree-sitter-bash",
        commit="a06c2e4415e9bc0346c6b86d401879ffb44058f7",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/parser.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
    ),
    "go": GrammarSpec(
        language="go",
        owner="tree-sitter",
        repo="tree-sitter-go",
        commit="2346a3ab1bb3857b48b29d779a1ef9799a248cd7",
        required_paths=(
            "src/parser.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
    ),
    "java": GrammarSpec(
        language="java",
        owner="tree-sitter",
        repo="tree-sitter-java",
        commit="e10607b45ff745f5f876bfa3e94fbcc6b44bdc11",
        required_paths=(
            "src/parser.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
    ),
    "ruby": GrammarSpec(
        language="ruby",
        owner="tree-sitter",
        repo="tree-sitter-ruby",
        commit="ad907a69da0c8a4f7a943a7fe012712208da6dee",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
    ),
    "csharp": GrammarSpec(
        language="csharp",
        owner="tree-sitter",
        repo="tree-sitter-c-sharp",
        commit="5d0a9d993d8b6d0c531979d3d27158c17a033679",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
    ),
    "php": GrammarSpec(
        language="php",
        owner="tree-sitter",
        repo="tree-sitter-php",
        commit="5c10d02ee7baab9c3dc3b269707bf8376b332b12",
        required_paths=(
            "php/src/parser.c",
            "php/src/scanner.c",
            "php/src/tree_sitter/alloc.h",
            "php/src/tree_sitter/array.h",
            "php/src/tree_sitter/parser.h",
            "common/scanner.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
        parser_subdirectory="php",
    ),
    "kotlin": GrammarSpec(
        language="kotlin",
        owner="fwcd",
        repo="tree-sitter-kotlin",
        commit="d6af96d2e23ef0a8ff5ab512864378cf08fba311",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/binding.c",
        ),
        inject_python_binding=True,
    ),
    "scala": GrammarSpec(
        language="scala",
        owner="tree-sitter",
        repo="tree-sitter-scala",
        commit="f1a92e8da826ef8125bc20bd89cecd284d467195",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/tree_sitter_scala/binding.c",
        ),
    ),
    "dart": GrammarSpec(
        language="dart",
        owner="UserNobody14",
        repo="tree-sitter-dart",
        commit="0038280b774b65c1b89ba7fec50624d8baed9fe1",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/tree_sitter_dart/binding.c",
        ),
    ),
    "lua": GrammarSpec(
        language="lua",
        owner="tree-sitter-grammars",
        repo="tree-sitter-lua",
        commit="10fe0054734eec83049514ea2e718b2a56acd0c9",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/tree_sitter_lua/binding.c",
        ),
    ),
    "c": GrammarSpec(
        language="c",
        owner="tree-sitter",
        repo="tree-sitter-c",
        commit="d15369af3cb6031badc69eb02c809f5894bd6234",
        required_paths=(
            "src/parser.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/tree_sitter_c/binding.c",
        ),
    ),
    "cpp": GrammarSpec(
        language="cpp",
        owner="tree-sitter",
        repo="tree-sitter-cpp",
        commit="70095df84e82f9d022ed884aaf6d002dca0cc11d",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/tree_sitter_cpp/binding.c",
        ),
    ),
    "objc": GrammarSpec(
        language="objc",
        owner="tree-sitter-grammars",
        repo="tree-sitter-objc",
        commit="181a81b8f23a2d593e7ab4259981f50122909fda",
        required_paths=(
            "src/parser.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/tree_sitter_objc/binding.c",
        ),
    ),
    "elixir": GrammarSpec(
        language="elixir",
        owner="elixir-lang",
        repo="tree-sitter-elixir",
        commit="8361af680e6a25bd0cf2467f9134e452592fe841",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/tree_sitter_elixir/binding.c",
        ),
    ),
    "gdscript": GrammarSpec(
        language="gdscript",
        owner="PrestonKnopp",
        repo="tree-sitter-gdscript",
        commit="872e2e96905892c954da4101c74b884d0155f4d8",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/tree_sitter_gdscript/binding.c",
        ),
    ),
    "r": GrammarSpec(
        language="r",
        owner="r-lib",
        repo="tree-sitter-r",
        commit="58a22794466c0fc15b0d3b40531db751593721e8",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/tree_sitter_r/binding.c",
        ),
    ),
    "julia": GrammarSpec(
        language="julia",
        owner="tree-sitter",
        repo="tree-sitter-julia",
        commit="e0f9dcd180fdcfcfa8d79a3531e11d99e79321d3",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
            "bindings/python/tree_sitter_julia/binding.c",
        ),
    ),
    "perl": GrammarSpec(
        language="perl",
        owner="tree-sitter-perl",
        repo="tree-sitter-perl",
        commit="20ba11842e73d4187f606aa832372a3bc125fbab",
        required_paths=(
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
        ),
    ),
    "vue": GrammarSpec(
        language="vue",
        owner="tree-sitter-grammars",
        repo="tree-sitter-vue",
        commit="ce8011a414fdf8091f4e4071752efc376f4afb08",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tag.h",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
        ),
    ),
    "svelte": GrammarSpec(
        language="svelte",
        owner="Himujjal",
        repo="tree-sitter-svelte",
        commit="60ea1d673a1a3eeeb597e098d9ada9ed0c79ef4b",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/allocator.h",
            "src/ekstring.h",
            "src/tag.h",
            "src/tree_sitter/parser.h",
            "src/uthash.h",
            "src/vc_vector.h",
        ),
    ),
    "zig": GrammarSpec(
        language="zig",
        owner="maxxnino",
        repo="tree-sitter-zig",
        commit="a80a6e9be81b33b182ce6305ae4ea28e29211bd5",
        required_paths=(
            "src/parser.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
        ),
    ),
    "swift": GrammarSpec(
        language="swift",
        owner="alex-pinkus",
        repo="tree-sitter-swift",
        commit="82bb3a533e0801fd2bbaa11dc49676e10bf41948",
        required_paths=(
            "src/parser.c",
            "src/scanner.c",
            "src/tree_sitter/alloc.h",
            "src/tree_sitter/array.h",
            "src/tree_sitter/parser.h",
        ),
    ),
}


# Grammar patches kept in this repository (docs/GRAMMAR-PROVISIONING.md).
# `grammar-patches/<language>/*.patch` change the pinned upstream source;
# `grammars/<language>/` holds the files that
# `tools/regenerate_patched_grammars.py` generated from the patched source,
# with `STAMP.json` naming the pin and the patches they came from.
VENDOR_ROOT = Path(__file__).resolve().parent.parent / "vendor"
STAMP_NAME = "STAMP.json"
# Records which pin (and patches) a prepared source directory came from,
# so a directory staged from an older pin is not reused.
SOURCE_MARKER = ".dagayn-source"


def get_grammar_patch_dir(language: str) -> Path:
    return VENDOR_ROOT / "grammar-patches" / language


def get_patched_grammar_dir(language: str) -> Path:
    return VENDOR_ROOT / "grammars" / language


def grammar_patch_files(language: str) -> list[Path]:
    patch_dir = get_grammar_patch_dir(language)
    if not patch_dir.is_dir():
        return []
    return sorted(patch_dir.glob("*.patch"))


def grammar_patch_digest(language: str) -> str | None:
    """SHA-256 over the language's patch files, or None when it has none."""
    patches = grammar_patch_files(language)
    if not patches:
        return None
    digest = hashlib.sha256()
    for patch in patches:
        digest.update(patch.name.encode("utf-8"))
        digest.update(b"\0")
        digest.update(patch.read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


def grammar_source_identity(language: str) -> str:
    """The pin, plus the patch digest for a patched grammar."""
    spec = GRAMMAR_SPECS[language]
    digest = grammar_patch_digest(language)
    if digest is None:
        return spec.commit
    return f"{spec.commit}+patches.{digest}"


def check_patched_grammar(language: str) -> list[str]:
    """Problems with the committed generated files of a patched grammar.

    Empty when the language has no patches, or when `STAMP.json` matches the
    pin and the patches and every generated file matches its recorded hash.
    """
    spec = GRAMMAR_SPECS[language]
    digest = grammar_patch_digest(language)
    patched_dir = get_patched_grammar_dir(language)
    stamp_path = patched_dir / STAMP_NAME
    if digest is None:
        if stamp_path.exists():
            return [f"{stamp_path} exists but {get_grammar_patch_dir(language)} has no patches"]
        return []
    hint = f"run `python tools/regenerate_patched_grammars.py {language}`"
    if not stamp_path.exists():
        return [f"{stamp_path} is missing; {hint}"]
    stamp = json.loads(stamp_path.read_text(encoding="utf-8"))
    problems = []
    if stamp.get("commit") != spec.commit:
        problems.append(
            f"{stamp_path} was generated from {stamp.get('commit')}, "
            f"but the pin is {spec.commit}; {hint}"
        )
    if stamp.get("patches_sha256") != digest:
        problems.append(f"{stamp_path} does not match the current patches; {hint}")
    for rel_path, recorded in stamp.get("files", {}).items():
        try:
            content = _read_generated_file(patched_dir, rel_path)
        except FileNotFoundError:
            problems.append(f"{patched_dir / rel_path} is missing; {hint}")
            continue
        if hashlib.sha256(content).hexdigest() != recorded:
            problems.append(f"{patched_dir / rel_path} does not match {stamp_path}; {hint}")
    return problems


def get_grammar_cache_root() -> Path:
    override = os.environ.get("DAGAYN_GRAMMAR_CACHE_DIR")
    if override:
        return Path(override).expanduser().resolve()
    return get_user_cache_root() / "grammars"


def get_user_cache_root() -> Path:
    """The directory of what dagayn downloads for this user."""
    if os.name == "nt" and (local_app_data := os.environ.get("LOCALAPPDATA")):
        return Path(local_app_data) / "dagayn"
    home = Path.home()
    if os.name == "nt":
        return home / "AppData" / "Local" / "dagayn"
    if sys.platform == "darwin":
        return home / "Library" / "Caches" / "dagayn"
    xdg_cache = os.environ.get("XDG_CACHE_HOME")
    if xdg_cache:
        return Path(xdg_cache).expanduser().resolve() / "dagayn"
    return home / ".cache" / "dagayn"


def get_packaged_grammar_root() -> Path:
    return Path(__file__).resolve().parent / "_vendor_grammars"


def get_packaged_grammar_source(language: str) -> Path | None:
    spec = GRAMMAR_SPECS[language]
    target_dir = get_packaged_grammar_root() / language
    if _is_ready(spec, target_dir):
        _inject_assets(spec, target_dir)
        return target_dir
    return None


def ensure_vendor_grammar_source(language: str) -> Path:
    if packaged := get_packaged_grammar_source(language):
        return packaged

    spec = GRAMMAR_SPECS[language]
    cache_root = get_grammar_cache_root()
    target_dir = cache_root / spec.cache_dir_name

    if _is_ready(spec, target_dir):
        _inject_assets(spec, target_dir)
        return target_dir

    if target_dir.exists():
        shutil.rmtree(target_dir)

    cache_root.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix=f"{spec.language}-grammar-", dir=cache_root) as tmp_dir:
        tmp_root = Path(tmp_dir)
        archive_path = tmp_root / "source.tar.gz"
        extracted_dir = tmp_root / "extracted"
        allowed = frozenset(Path(p).parts[0] for p in spec.required_paths)
        _download_archive(spec, archive_path)
        _extract_archive(
            archive_path,
            extracted_dir,
            source_subdirectory=spec.source_subdirectory,
            allowed_toplevel_dirs=allowed,
        )
        _apply_patched_files(spec, extracted_dir)
        _inject_assets(spec, extracted_dir)
        _validate_required_paths(spec, extracted_dir)
        _write_source_marker(spec, extracted_dir)

        if target_dir.exists():
            if _is_ready(spec, target_dir):
                return target_dir
            shutil.rmtree(target_dir)
        shutil.move(str(extracted_dir), str(target_dir))

    return target_dir


def ensure_all_vendor_grammar_sources(
    languages: Iterable[str] | None = None,
) -> dict[str, Path]:
    requested = tuple(languages or GRAMMAR_SPECS)
    return {language: ensure_vendor_grammar_source(language) for language in requested}


def stage_packaged_vendor_grammar_sources(
    destination_root: Path,
    languages: Iterable[str] | None = None,
) -> dict[str, Path]:
    requested = tuple(languages or GRAMMAR_SPECS)
    destination_root.mkdir(parents=True, exist_ok=True)

    staged: dict[str, Path] = {}
    for language in requested:
        spec = GRAMMAR_SPECS[language]
        source_dir = ensure_vendor_grammar_source(language)
        target_dir = destination_root / language
        if target_dir.exists():
            shutil.rmtree(target_dir)
        allowed = frozenset(Path(p).parts[0] for p in spec.required_paths)
        source_dir_str = str(source_dir)

        def _ignore_extras(directory: str, contents: list[str]) -> set[str]:
            if directory != source_dir_str:
                return set()
            return {
                name for name in contents if name not in allowed and (source_dir / name).is_dir()
            }

        shutil.copytree(source_dir, target_dir, ignore=_ignore_extras)
        _inject_assets(spec, target_dir)
        _validate_required_paths(spec, target_dir)
        staged[language] = target_dir
    return staged


def _download_archive(spec: GrammarSpec, archive_path: Path) -> None:
    url = spec.archive_url
    if not url.startswith("https://"):
        raise ValueError(f"refusing to fetch grammar from non-HTTPS URL: {url}")
    request = Request(url, headers={"User-Agent": "dagayn-grammar-fetch/1.0"})
    with urlopen(request) as response, archive_path.open("wb") as fh:  # nosec B310
        shutil.copyfileobj(response, fh)


def _extract_archive(
    archive_path: Path,
    destination: Path,
    *,
    source_subdirectory: str | None = None,
    allowed_toplevel_dirs: frozenset[str] | None = None,
) -> None:
    subdir_parts = Path(source_subdirectory).parts if source_subdirectory else ()
    destination.mkdir(parents=True, exist_ok=True)
    with tarfile.open(archive_path, "r:gz") as archive:
        members = [member for member in archive.getmembers() if member.isdir() or member.isfile()]
        root_name = _archive_root_name(members)
        for member in members:
            rel_path = _relative_member_path(member.name, root_name)
            if rel_path is None:
                continue
            if subdir_parts:
                if rel_path.parts[: len(subdir_parts)] != subdir_parts:
                    continue
                remaining = rel_path.parts[len(subdir_parts) :]
                if not remaining:
                    continue
                rel_path = Path(*remaining)
            if allowed_toplevel_dirs is not None and rel_path.parts[0] not in allowed_toplevel_dirs:
                continue
            target = destination / rel_path
            if member.isdir():
                target.mkdir(parents=True, exist_ok=True)
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            source = archive.extractfile(member)
            if source is None:
                raise OSError(f"failed to read archive member {member.name}")
            with source, target.open("wb") as fh:
                shutil.copyfileobj(source, fh)


def _archive_root_name(members: list[tarfile.TarInfo]) -> str:
    roots = {Path(member.name).parts[0] for member in members if Path(member.name).parts}
    if len(roots) != 1:
        raise OSError(f"unexpected archive layout: {sorted(roots)}")
    return next(iter(roots))


def _relative_member_path(member_name: str, root_name: str) -> Path | None:
    parts = Path(member_name).parts
    if not parts:
        return None
    if parts[0] != root_name:
        raise OSError(f"unexpected archive member root: {member_name}")
    rel_parts = parts[1:]
    if not rel_parts:
        return None
    if any(part == ".." for part in rel_parts):
        raise OSError(f"unsafe archive path: {member_name}")
    return Path(*rel_parts)


def _inject_assets(spec: GrammarSpec, destination: Path) -> None:
    if not spec.inject_python_binding:
        return
    binding_path = destination / "bindings" / "python" / "binding.c"
    binding = _generate_binding_c(spec.language)
    # Rewriting an unchanged file would bump its mtime and make Cargo rerun
    # the grammar build script, which reads it.
    if binding_path.exists() and binding_path.read_text(encoding="utf-8") == binding:
        return
    binding_path.parent.mkdir(parents=True, exist_ok=True)
    binding_path.write_text(binding, encoding="utf-8")


def _validate_required_paths(spec: GrammarSpec, destination: Path) -> None:
    missing = [path for path in spec.required_paths if not (destination / path).exists()]
    if missing:
        raise OSError(
            f"fetched {spec.language} grammar is missing required files: {', '.join(missing)}"
        )


def _is_ready(spec: GrammarSpec, destination: Path) -> bool:
    return (
        destination.exists()
        and all((destination / path).exists() for path in spec.required_paths)
        and _read_source_marker(destination) == grammar_source_identity(spec.language)
    )


def _read_source_marker(destination: Path) -> str | None:
    try:
        return (destination / SOURCE_MARKER).read_text(encoding="utf-8").strip()
    except FileNotFoundError:
        return None


def _write_source_marker(spec: GrammarSpec, destination: Path) -> None:
    (destination / SOURCE_MARKER).write_text(
        grammar_source_identity(spec.language) + "\n", encoding="utf-8"
    )


def _read_generated_file(patched_dir: Path, rel_path: str) -> bytes:
    plain = patched_dir / rel_path
    if plain.exists():
        return plain.read_bytes()
    return gzip.decompress((patched_dir / f"{rel_path}.gz").read_bytes())


def _apply_patched_files(spec: GrammarSpec, destination: Path) -> None:
    """Overwrites the upstream files a patched grammar regenerated."""
    if grammar_patch_digest(spec.language) is None:
        return
    if problems := check_patched_grammar(spec.language):
        raise OSError("; ".join(problems))
    patched_dir = get_patched_grammar_dir(spec.language)
    stamp = json.loads((patched_dir / STAMP_NAME).read_text(encoding="utf-8"))
    for rel_path in stamp["files"]:
        target = destination / rel_path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(_read_generated_file(patched_dir, rel_path))


def main() -> int:
    for language, path in ensure_all_vendor_grammar_sources().items():
        print(f"{language}: {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
