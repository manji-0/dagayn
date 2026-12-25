"""The store's transitive ``TESTED_BY`` lookup."""

from pathlib import Path

import pytest

from dagayn.graph import GraphStore
from dagayn.parser import EdgeInfo, NodeInfo
from dagayn.paths import get_db_path


class TestTransitiveTests:
    @pytest.fixture(autouse=True)
    def _repo(self, tmp_path: Path):
        self.root = tmp_path / "repo"
        (self.root / ".git").mkdir(parents=True)
        self.store = GraphStore(str(get_db_path(self.root)))
        yield
        self.store.close()

    def _add_func(self, name: str, path: str, *, is_test: bool = False) -> None:
        self.store.upsert_node(
            NodeInfo(
                kind="Test" if is_test else "Function",
                name=name,
                file_path=path,
                line_start=1,
                line_end=20,
                language="python",
                is_test=is_test,
            )
        )

    def _add_tested_by(self, source: str, target: str, file_path: str) -> None:
        self.store.upsert_edge(
            EdgeInfo(
                kind="TESTED_BY",
                source=source,
                target=target,
                file_path=file_path,
                line=1,
            )
        )

    def test_get_transitive_tests_skips_bare_fallback_when_qualified_exists(self):
        """Bare TESTED_BY fallback is skipped once qualified coverage is found."""
        self._add_func("process", path="pkg/alpha.py")
        self._add_func("test_process_alpha", path="tests/test_alpha.py", is_test=True)
        self._add_func("test_process_other", path="tests/test_other.py", is_test=True)
        self._add_tested_by(
            "pkg/alpha.py::process",
            "tests/test_alpha.py::test_process_alpha",
            "tests/test_alpha.py",
        )
        self._add_tested_by(
            "process",
            "tests/test_other.py::test_process_other",
            "tests/test_other.py",
        )
        self.store.commit()

        tests = self.store.get_transitive_tests("pkg/alpha.py::process")

        assert [item["qualified_name"] for item in tests] == [
            "tests/test_alpha.py::test_process_alpha"
        ]

    def test_get_transitive_tests_keeps_bare_tested_by_when_qualified_missing(self):
        """Bare TESTED_BY sources remain available when qualified lookup is empty."""
        self._add_func("store_file_batch_tx", path="crates/dagayn-graph/src/helpers.rs")
        self._add_func(
            "stores_file_batch_edge_metadata_once_per_call_site",
            path="crates/dagayn-graph/src/tests.rs",
            is_test=True,
        )
        self._add_tested_by(
            "store_file_batch_tx",
            "crates/dagayn-graph/src/tests.rs::stores_file_batch_edge_metadata_once_per_call_site",
            "crates/dagayn-graph/src/tests.rs",
        )
        self.store.commit()

        node = self.store.get_node("crates/dagayn-graph/src/helpers.rs::store_file_batch_tx")
        assert node is not None

        tests = self.store.get_transitive_tests(node.qualified_name)

        assert tests[0]["qualified_name"] == (
            "crates/dagayn-graph/src/tests.rs::stores_file_batch_edge_metadata_once_per_call_site"
        )
