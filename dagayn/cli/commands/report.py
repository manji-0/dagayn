"""report command — argument registration and handler."""

from __future__ import annotations

import argparse
import sys
from contextlib import closing
from pathlib import Path


def register_command(sub: argparse._SubParsersAction) -> argparse.ArgumentParser:
    """Register the report subcommand. Returns the subparser."""
    cmd = sub.add_parser("report", help="Write an HTML page of structural health and test density")
    cmd.add_argument(
        "--coverage",
        type=Path,
        default=None,
        metavar="LCOV",
        help="LCOV file of a test run; without it, test density is estimated from the call graph",
    )
    cmd.add_argument(
        "--by",
        choices=["directory", "file", "package"],
        default="directory",
        help="What one point on the charts is (default: directory)",
    )
    cmd.add_argument(
        "--path",
        action="append",
        default=None,
        metavar="PREFIX",
        help="Only scopes that start with this (repeatable), such as src/",
    )
    cmd.add_argument(
        "--output",
        type=Path,
        default=None,
        help="HTML file to write (default: report.html in the graph's directory)",
    )
    cmd.add_argument("--repo", default=None, help="Repository root (auto-detected)")
    return cmd


def handle(args: argparse.Namespace) -> None:
    """Write the page and print its headline numbers."""
    from ...graph import GraphStore
    from ...health_report import CoverageError, build_report, render_html, summary_lines
    from ...incremental_files import find_project_root
    from ...paths import db_path_for

    root = (Path(args.repo) if args.repo else find_project_root()).resolve()
    db_path = db_path_for(root)
    if not db_path.is_file():
        print(f"dagayn: no graph for {root}; run 'dagayn build' first", file=sys.stderr)
        sys.exit(1)
    with closing(GraphStore(db_path)) as store:
        try:
            report = build_report(
                store, root, scope_kind=args.by, prefixes=args.path, coverage=args.coverage
            )
        except CoverageError as exc:
            print(f"dagayn: {exc}", file=sys.stderr)
            sys.exit(1)
    if not report["scopes"]:
        print("dagayn: no imports between these scopes, so nothing to report", file=sys.stderr)
        sys.exit(1)
    output = args.output or db_path.with_name("report.html")
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(render_html(report), encoding="utf-8")
    print("\n".join(summary_lines(report)))
    print(f"Report: {output.resolve()}")
