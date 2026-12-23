"""The scip-go download: pinned, checked, cached, and refused with a reason."""

from __future__ import annotations

import hashlib
import io
import os
import tarfile
from pathlib import Path
from urllib.error import URLError

import pytest

from dagayn import scip_go
from dagayn.scip_go import ScipGoUnavailableError, ensure_scip_go

_BINARY = b"#!/bin/sh\n"


def _archive(name: str) -> bytes:
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w:gz") as tar:
        for member, content in ((name, _BINARY), ("LICENSE", b"Apache")):
            info = tarfile.TarInfo(member)
            info.size = len(content)
            tar.addfile(info, io.BytesIO(content))
    return buffer.getvalue()


_RELEASE = _archive("scip-go")


@pytest.fixture
def downloads(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> list[str]:
    """A supported machine with Go, an empty cache, and a release holding
    ``_RELEASE``; returns the platforms downloaded for."""
    seen: list[str] = []

    def download(target: str) -> bytes:
        seen.append(target)
        return _RELEASE

    monkeypatch.setattr(scip_go, "get_user_cache_root", lambda: tmp_path)
    monkeypatch.setattr(scip_go.shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(scip_go.sys, "platform", "linux")
    monkeypatch.setattr(scip_go.platform, "machine", lambda: "x86_64")
    monkeypatch.setitem(scip_go._ARCHIVES, "linux-amd64", hashlib.sha256(_RELEASE).hexdigest())
    monkeypatch.setattr(scip_go, "_download", download)
    return seen


def _files(root: Path) -> list[Path]:
    return [path for path in root.rglob("*") if path.is_file()]


def test_the_binary_is_downloaded_once(downloads: list[str], tmp_path: Path) -> None:
    program = ensure_scip_go()
    assert program.read_bytes() == _BINARY
    assert os.access(program, os.X_OK)
    assert ensure_scip_go() == program
    assert downloads == ["linux-amd64"]
    assert _files(tmp_path) == [program]


def test_another_checksum_is_refused_and_nothing_is_kept(
    downloads: list[str], tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setitem(scip_go._ARCHIVES, "linux-amd64", "0" * 64)
    with pytest.raises(ScipGoUnavailableError, match="not the pinned"):
        ensure_scip_go()
    assert _files(tmp_path) == []


def test_an_archive_without_the_binary_is_refused(
    downloads: list[str], tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    other = _archive("other")
    monkeypatch.setitem(scip_go._ARCHIVES, "linux-amd64", hashlib.sha256(other).hexdigest())
    monkeypatch.setattr(scip_go, "_download", lambda _target: other)
    with pytest.raises(ScipGoUnavailableError, match="holds no scip-go"):
        ensure_scip_go()
    assert _files(tmp_path) == []


def test_a_failed_download_says_how_to_install(
    downloads: list[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    def offline(_target: str) -> bytes:
        raise URLError("offline")

    monkeypatch.setattr(scip_go, "_download", offline)
    with pytest.raises(ScipGoUnavailableError, match=f"offline.*scip-go@v{scip_go.VERSION}"):
        ensure_scip_go()


def test_nothing_is_downloaded_where_scip_go_could_not_run(
    downloads: list[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(scip_go.platform, "machine", lambda: "riscv64")
    with pytest.raises(ScipGoUnavailableError, match="no binary for linux-riscv64"):
        ensure_scip_go()
    monkeypatch.setattr(scip_go.shutil, "which", lambda _name: None)
    with pytest.raises(ScipGoUnavailableError, match="needs the Go toolchain"):
        ensure_scip_go()
    assert downloads == []
