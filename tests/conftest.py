"""Shared pytest setup for tests that run the Rust programs."""

from __future__ import annotations

import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]


@pytest.fixture(scope="session", autouse=True)
def release_build() -> None:
    """Build the release programs once so tests never use a missing or old copy.

    Parameters: none.
    Returns: None.
    """
    print("parameters=none")
    if shutil.which("cargo") is None:
        pytest.skip("cargo is not installed, so the Rust programs cannot be built")
    result = subprocess.run(
        ["cargo", "build", "--release", "--locked", "--quiet"],
        cwd=ROOT, capture_output=True, text=True, check=False,
    )
    assert result.returncode == 0, f"cargo build failed:\n{result.stderr}"
    print(None)
