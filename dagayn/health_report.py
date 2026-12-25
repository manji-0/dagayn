"""The page ``dagayn report`` writes: structure against test density.

The Rust graph code measures the scopes (stability, abstractness, import
cycles) and says which functions a test reaches. This module adds a test run's
line coverage when there is one, and fills ``health_report.html``.
"""

from __future__ import annotations

import html
import json
from collections import defaultdict
from pathlib import Path
from typing import Any

from .graph import GraphStore

#: A share of fewer functions than this says little about a scope.
MIN_FUNCTIONS = 3
#: How far test density may fall below stability before a scope is short.
SHORT_BY = 0.1
#: A scope only one other uses is not where a missing test costs most.
SHORT_MIN_USERS = 2
#: Stable and concrete: hard to change, with nothing abstract to depend on.
RIGID_STABILITY = 0.7
RIGID_ABSTRACTNESS = 0.3
RIGID_MIN_USERS = 3
#: Scopes named on the charts.
MAX_HIGHLIGHTS = 5

type LineHits = dict[str, dict[int, int]]


class CoverageError(ValueError):
    """The coverage file cannot be used for this repository."""


def read_lcov(path: Path, repo_root: Path) -> LineHits:
    """Hits per line of each file in an LCOV tracefile, by repository path."""
    hits: LineHits = {}
    current: dict[int, int] | None = None
    root = repo_root.resolve()
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        raise CoverageError(f"cannot read {path}: {exc}") from exc
    for line in text.splitlines():
        if line.startswith("SF:"):
            source = Path(line[3:].strip())
            if source.is_absolute():
                source = source.resolve()
                if not source.is_relative_to(root):
                    current = None
                    continue
                source = source.relative_to(root)
            current = hits.setdefault(source.as_posix(), {})
        elif line.startswith("DA:") and current is not None:
            try:
                number, count = line[3:].split(",")[:2]
                at, ran = int(number), int(count)
            except ValueError as exc:
                raise CoverageError(f"{path}: malformed line {line!r}") from exc
            current[at] = current.get(at, 0) + ran
        elif line == "end_of_record":
            current = None
    if not any(hits.values()):
        raise CoverageError(f"{path} has no LCOV line records for files under {root}")
    return hits


def _drop_definition_lines(hits: LineHits, repo_root: Path) -> None:
    """Forget Python ``def`` and decorator lines, which run on import.

    The graph keeps the ``@overload`` stubs and the implementation, or a
    property's getter and setter, as one function, so such lines sit inside
    its span and would make it look called.
    """
    for name, lines in hits.items():
        if not name.endswith(".py"):
            continue
        try:
            source = (repo_root / name).read_text(encoding="utf-8").splitlines()
        except (OSError, UnicodeDecodeError):
            continue
        for at, text in enumerate(source, start=1):
            if text.lstrip().startswith(("def ", "async def ", "@")):
                lines.pop(at, None)


def ran(function: dict[str, Any], hits: LineHits) -> bool | None:
    """Whether a test run entered the function; ``None`` when the coverage
    does not say. The first line of a Python or JavaScript function runs when
    its module loads, so only the lines after it count, and a one-line
    function is not measured."""
    lines = hits.get(function["file"], {})
    body = [
        lines[at]
        for at in range(function["line_start"] + 1, function["line_end"] + 1)
        if at in lines
    ]
    return any(body) if body else None


def _scope_rows(health: dict[str, Any], hits: LineHits | None) -> list[dict[str, Any]]:
    tested: dict[str, list[bool]] = defaultdict(list)
    rows: list[dict[str, Any]] = []
    for function in health["functions"]:
        verdict = function["tested"] if hits is None else ran(function, hits)
        if verdict is not None:
            tested[function["scope"]].append(verdict)
    for scope in health["scopes"]:
        verdicts = tested[scope["scope"]]
        stability = round(1 - scope["instability"], 4)
        density = None
        if len(verdicts) >= MIN_FUNCTIONS:
            density = round(sum(verdicts) / len(verdicts), 4)
        gap = 0.0 if density is None else max(0.0, stability - density)
        rows.append(
            {
                "scope": scope["scope"],
                "stability": stability,
                "instability": scope["instability"],
                "abstractness": scope.get("abstractness"),
                "distance": scope.get("distance"),
                "users": scope["ca"],
                "uses": scope["ce"],
                "functions": len(verdicts),
                "density": density,
                "gap": round(gap, 4),
                "short": gap >= SHORT_BY and scope["ca"] >= SHORT_MIN_USERS,
            }
        )
    rows.sort(key=lambda row: (-row["gap"] * row["users"], -row["users"], row["scope"]))
    return rows


def build_report(
    store: GraphStore,
    repo_root: Path,
    *,
    scope_kind: str = "directory",
    prefixes: list[str] | None = None,
    coverage: Path | None = None,
) -> dict[str, Any]:
    """The numbers of the page, as the page reads them."""
    hits = read_lcov(coverage, repo_root) if coverage else None
    if hits is not None:
        _drop_definition_lines(hits, repo_root)

    def measure(kind: str, with_reach: bool) -> dict[str, Any]:
        return json.loads(store.health_json(repo_root, kind, prefixes, with_reach))

    health = measure(scope_kind, hits is None)
    if hits is not None and all(ran(each, hits) is None for each in health["functions"]):
        raise CoverageError(f"{coverage} covers no function the graph has; run `dagayn update`")
    rows = _scope_rows(health, hits)
    typed = [row for row in rows if row["abstractness"] is not None]
    report: dict[str, Any] = {
        "repo": repo_root.name,
        "scope_kind": scope_kind,
        "prefixes": prefixes or [],
        "measured": hits is not None,
        "scopes": rows,
        "highlights": [row["scope"] for row in rows if row["short"]][:MAX_HIGHLIGHTS],
        "short": sum(row["short"] for row in rows),
        "rigid": sum(
            row["stability"] >= RIGID_STABILITY
            and row["abstractness"] <= RIGID_ABSTRACTNESS
            and row["users"] >= RIGID_MIN_USERS
            for row in typed
        ),
        "typed": len(typed),
        "with_abstract_types": sum(row["abstractness"] > 0 for row in typed),
        "groups": sorted(health["groups"], key=len, reverse=True),
        "dependency_count": len(health["dependencies"]),
        "against_sdp": [each for each in health["dependencies"] if each["violates_sdp"]],
        "packages": None,
    }
    # The principles are about components: say how the declared ones do too.
    # A path prefix does not match a package's name.
    if scope_kind != "package" and not prefixes:
        packages = measure("package", False)
        if packages["scopes"]:
            report["packages"] = {
                "count": len(packages["scopes"]),
                "in_cycles": sum(map(len, packages["groups"])),
                "dependencies": len(packages["dependencies"]),
                "against_sdp": packages["violation_count"],
            }
    return report


def render_html(report: dict[str, Any]) -> str:
    """One page that opens without a network."""
    template = Path(__file__).with_name("health_report.html").read_text(encoding="utf-8")
    # `<` cannot end the script element the data sits in.
    data = json.dumps(report, ensure_ascii=False).replace("<", "\\u003c")
    title = html.escape(f"{report['repo']}: structure and tests")
    return template.replace("__TITLE__", title, 1).replace("__DATA__", data, 1)


def summary_lines(report: dict[str, Any]) -> list[str]:
    """What the terminal says about the page."""
    scopes, kind = report["scopes"], report["scope_kind"]
    in_cycles = sum(map(len, report["groups"]))
    source = "coverage" if report["measured"] else "call graph estimate, candidates only"
    lines = [
        f"ADP: {in_cycles} / {len(scopes)} scopes (by {kind}) in an import cycle",
        f"SDP: {len(report['against_sdp'])} / {report['dependency_count']} dependencies"
        " on a less stable scope",
        f"SAP: stable but concrete scopes: {report['rigid']}",
        f"Tests ({source}): scopes short of tests for their stability: {report['short']}",
    ]
    if packages := report["packages"]:
        lines.insert(
            2,
            f"Packages: {packages['in_cycles']} / {packages['count']} in a cycle,"
            f" {packages['against_sdp']} / {packages['dependencies']} dependencies against SDP",
        )
    by_scope = {row["scope"]: row for row in scopes}
    for name in report["highlights"]:
        row = by_scope[name]
        lines.append(
            f"  {name}: density {row['density']:.0%}, stability {row['stability']:.2f},"
            f" used by {row['users']}"
        )
    return lines
