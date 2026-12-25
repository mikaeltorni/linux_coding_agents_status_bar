"""Tests for installer shell behavior that needs no installation."""

from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def test_claude_status_bar_build_keeps_existing_rustup_toolchain():
    """The release build must see an already installed rustup toolchain.

    Parameters: none.

    Returns: None.
    """
    print("parameters=none")
    text = (ROOT / "lib" / "status_bar_install_lib.sh").read_text(encoding="utf-8")
    assert "command -v cargo" in text
    assert 'CARGO_HOME="$TARGET_HOME/.cargo"' in text
    assert 'RUSTUP_HOME="$TARGET_HOME/.rustup"' in text
    assert "--locked" in text
    print(None)


def test_readonly_flags_route_through_the_shared_framework_helper():
    """Side-effect-free flags must not fall through to main().

    The hand-maintained list omitted --uninstall and --export-selection, so an
    uninstall ran through main() and wrapped itself in the "Installing agent
    TUI status bars" / "Status bar setup complete." banners.
    """
    text = (ROOT / "scripts" / "install_standalone.sh").read_text(encoding="utf-8")

    assert "isc_route_readonly_args" in text
    assert "--list-components|--list-configurable-components" not in text, (
        "hand-rolled readonly flag list reintroduced"
    )


def test_uninstall_does_not_print_install_banners():
    """An uninstall must not announce an installation."""
    import subprocess

    functions_dir = ROOT.parent / "linux_installation_scripts_functions"
    if not functions_dir.is_dir():
        functions_dir = Path.home() / "projects/linux_installation_scripts_functions"
    if not functions_dir.is_dir():
        import pytest

        pytest.skip("installer framework checkout unavailable")

    import os

    env = dict(os.environ, ISC_FUNCTIONS_DIR=str(functions_dir))
    result = subprocess.run(
        ["bash", str(ROOT / "scripts" / "install_standalone.sh"),
         "--uninstall", "definitely_not_a_component"],
        capture_output=True, text=True, timeout=120, env=env,
    )
    combined = result.stdout + result.stderr

    assert "Installing agent TUI status bars" not in combined
    assert "Status bar setup complete" not in combined
