"""The scip-go dagayn fetches for ``dagayn build --scip``.

scip-go is written in Go, so dagayn cannot link it as it links the TypeScript
and Python checkers. When a repository has a Go module and no scip-go is on
``PATH``, the pinned release binary is downloaded once from GitHub, checked
against the SHA-256 recorded here, and kept in the user's cache directory.
"""

from __future__ import annotations

import hashlib
import io
import os
import platform
import shutil
import sys
import tarfile
import tempfile
from pathlib import Path
from urllib.request import Request, urlopen

from dagayn.vendor_grammars import get_user_cache_root

VERSION = "0.2.10"
INSTALL = f"go install github.com/scip-code/scip-go/cmd/scip-go@v{VERSION}"

# The platforms the release has a binary for, and each archive's SHA-256.
_ARCHIVES = {
    "darwin-arm64": "ea57a0a7bcd593aa4a520ddd3eff9503a9dc9c29ae890f503885b4650d976ecd",
    "linux-amd64": "880cc963e16bdf0e38fe624b8ed278eeddce32efd81056375a00dc1b6a0cfc93",
    "linux-arm64": "ad2d37f19062441ba73ed5192e74d3410b0ee870cfcb5650e92e338f2aef1327",
}
_MACHINES = {"x86_64": "amd64", "amd64": "amd64", "aarch64": "arm64", "arm64": "arm64"}
_DOWNLOAD_TIMEOUT = 60


class ScipGoUnavailableError(Exception):
    """Why dagayn cannot provide scip-go on this machine, and what to do."""


def _platform() -> str:
    machine = platform.machine().lower()
    return f"{sys.platform}-{_MACHINES.get(machine, machine)}"


def ensure_scip_go() -> Path:
    """The pinned scip-go, downloaded when the cache does not have it."""
    if shutil.which("go") is None:
        raise ScipGoUnavailableError(
            "scip-go needs the Go toolchain; install Go (https://go.dev/dl/)"
        )
    target = _platform()
    if target not in _ARCHIVES:
        raise ScipGoUnavailableError(
            f"scip-go {VERSION} has no binary for {target}; install it with `{INSTALL}`"
        )
    program = get_user_cache_root() / "scip-go" / f"{VERSION}-{target}" / "scip-go"
    if program.is_file():
        return program
    try:
        archive = _download(target)
        digest = hashlib.sha256(archive).hexdigest()
        if digest != _ARCHIVES[target]:
            raise ScipGoUnavailableError(
                f"the scip-go {VERSION} download for {target} has SHA-256 {digest}, "
                f"not the pinned {_ARCHIVES[target]}, and was discarded"
            )
        _install(archive, program)
    except (OSError, tarfile.TarError) as e:
        raise ScipGoUnavailableError(
            f"scip-go {VERSION} could not be downloaded ({type(e).__name__}: {e}); "
            f"install it with `{INSTALL}`"
        ) from e
    return program


def _download(target: str) -> bytes:
    url = (
        f"https://github.com/scip-code/scip-go/releases/download/v{VERSION}/scip-go-{target}.tar.gz"
    )
    request = Request(url, headers={"User-Agent": "dagayn-scip-go-fetch/1.0"})
    with urlopen(request, timeout=_DOWNLOAD_TIMEOUT) as response:  # nosec B310
        return response.read()


def _install(archive: bytes, program: Path) -> None:
    """Write the archive's ``scip-go`` to ``program``. The rename makes it
    appear whole, also when two builds fetch it at once."""
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:gz") as tar:
        try:
            member = tar.extractfile("scip-go")
        except KeyError:
            member = None
        if member is None:
            raise OSError("the archive holds no scip-go")
        content = member.read()
    program.parent.mkdir(parents=True, exist_ok=True)
    handle, partial = tempfile.mkstemp(prefix="scip-go-", dir=program.parent)
    try:
        with os.fdopen(handle, "wb") as fh:
            fh.write(content)
        os.chmod(partial, 0o755)  # noqa: S103  # nosec B103
        os.replace(partial, program)
    except BaseException:
        Path(partial).unlink(missing_ok=True)
        raise
