"""``dagayn report``: the numbers behind the page, from the command."""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

import pytest

from dagayn.health_report import CoverageError, read_lcov

DAGAYN = Path(sys.executable).with_name("dagayn")

_CORE = """from typing import overload


def used():
    return 1


def also_used():
    return 2


def unused():
    return 3


@overload
def never(x: int) -> int: ...
@overload
def never(x: str) -> str: ...
def never(x):
    return x
"""


@pytest.fixture(scope="module")
def repo(tmp_path_factory: pytest.TempPathFactory) -> Path:
    root = tmp_path_factory.mktemp("report") / "demo"
    files = {
        "core/base.py": _CORE,
        "api/a.py": "from core.base import used\n\n\ndef a():\n    return used()\n",
        "cli/b.py": "from core.base import also_used\n\n\ndef b():\n    return also_used()\n",
        "ring/x.py": "from knot.y import y\n\n\ndef x():\n    return y\n",
        "knot/y.py": "from ring.x import x\n\n\ndef y():\n    return x\n",
        "tests/test_base.py": (
            "from core.base import also_used, used\n\n\n"
            "def test_used():\n    assert used() == 1\n    assert also_used() == 2\n"
        ),
    }
    for name, text in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    (root / ".git").mkdir()
    subprocess.run([DAGAYN, "build", "--repo", root], check=True, capture_output=True)
    return root


def _run(repo: Path, *args: str | Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [DAGAYN, "report", "--repo", repo, *args], capture_output=True, text=True, check=False
    )


def _page_data(page: Path) -> dict[str, Any]:
    match = re.search(
        r'<script id="data" type="application/json">(.*?)</script>', page.read_text(), re.S
    )
    assert match
    return json.loads(match.group(1))


def _lcov(repo: Path, records: dict[str, dict[int, int]]) -> Path:
    path = repo / "lcov.info"
    path.write_text(
        "".join(
            f"SF:{name}\n"
            + "".join(f"DA:{at},{hits}\n" for at, hits in lines.items())
            + "end_of_record\n"
            for name, lines in records.items()
        )
    )
    return path


def test_the_page_estimates_density_from_the_call_graph(repo: Path) -> None:
    result = _run(repo)
    assert result.returncode == 0, result.stderr
    data = _page_data(repo / ".dagayn" / "report.html")
    core = next(row for row in data["scopes"] if row["scope"] == "core")
    assert (core["users"], core["uses"], core["stability"]) == (2, 0, 1.0)
    assert (core["functions"], core["density"]) == (4, 0.5)
    assert data["measured"] is False
    assert data["highlights"] == ["core"]
    assert data["groups"] == [["knot", "ring"]]
    assert "core: density 50%, stability 1.00, used by 2" in result.stdout
    assert "estimate, candidates only" in result.stdout


def test_coverage_replaces_the_estimate(repo: Path, tmp_path: Path) -> None:
    # Every `def` line ran when the module loaded, also the one that
    # implements the overloads of `never`; only three bodies ran.
    lines = {1: 1, 4: 1, 5: 1, 8: 1, 9: 1, 12: 1, 13: 1}
    lines |= {16: 1, 17: 1, 18: 1, 19: 1, 20: 1, 21: 0}
    page = tmp_path / "out" / "page.html"
    coverage = _lcov(repo, {str(repo / "core/base.py"): lines})
    result = _run(repo, "--coverage", coverage, "--output", page)
    assert result.returncode == 0, result.stderr
    data = _page_data(page)
    density = {row["scope"]: row["density"] for row in data["scopes"]}
    assert data["measured"] is True
    assert density["core"] == 0.75
    # The run says nothing about these, which is not the same as untested.
    assert density["api"] is None


def test_path_keeps_only_those_scopes(repo: Path, tmp_path: Path) -> None:
    page = tmp_path / "page.html"
    result = _run(repo, "--path", "core", "--path", "api", "--by", "file", "--output", page)
    assert result.returncode == 0, result.stderr
    assert {row["scope"] for row in _page_data(page)["scopes"]} == {"core/base.py", "api/a.py"}


def test_coverage_of_another_repository_is_an_error(repo: Path) -> None:
    result = _run(repo, "--coverage", _lcov(repo, {"/elsewhere/core/base.py": {2: 1}}))
    assert result.returncode == 1
    assert "no LCOV line records for files under" in result.stderr
    result = _run(repo, "--coverage", _lcov(repo, {"core/gone.py": {2: 1}}))
    assert result.returncode == 1
    assert "covers no function the graph has" in result.stderr


def test_a_repository_without_a_graph_is_an_error(tmp_path: Path) -> None:
    result = _run(tmp_path)
    assert result.returncode == 1
    assert "dagayn build" in result.stderr
    assert not (tmp_path / ".dagayn").exists()


def test_lcov_sums_repeated_records_and_rejects_malformed_lines(tmp_path: Path) -> None:
    trace = tmp_path / "lcov.info"
    trace.write_text("SF:a.py\nDA:2,0\nend_of_record\nSF:a.py\nDA:2,3,checksum\nend_of_record\n")
    assert read_lcov(trace, tmp_path) == {"a.py": {2: 3}}
    trace.write_text("SF:a.py\nDA:two,1\n")
    with pytest.raises(CoverageError, match="malformed"):
        read_lcov(trace, tmp_path)
