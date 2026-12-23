# Develop and test the coding agents status bar

[Back to the README](../README.md)

Repository dependencies, source layout and checks.

## Repository dependencies

This repository installs and runs **standalone**. It is consumed by `linux_programming_setup` in the master chain; that is a one-way relationship.

See the [public MT Stack project guide](https://github.com/mikaeltorni/mt_stack#related-linux-setup-projects) for standalone installation options.

## Development layout

```text
claude-status-bar              Rust JSON stdin → stdout command (Cargo.toml, src/)
status-bar-tools               Rust field, preview, tui, segment, and settings commands
status_bar_render.py           Python preview helper; the installed bar is the Rust binary
status_bar_format.py           Python formatting helper kept for the preview path
status_bar_config.py           Claude segment selection
status_bar_preview.py          Simulated previews for every agent TUI
agent_tui_catalog.py           Shared Codex/Qwen token catalog + TOML writer
agent_field_selection.py       Per-agent field-selection persistence
agent_field_configurator.py    Nested checklist TUI with live preview
agent_tui_install.py           Codex/Qwen TOML install helper
status_bar_segment_install.py  Claude segment config writer
installer/components.sh        Agent TUI component manifest
lib/status_bar_install_lib.sh  Install/configure/detect functions
```

Run tests:

```bash
cargo test --quiet
python3 -m pytest -q
```

Pipe a sample Claude payload:

```bash
echo '{"model":{"display_name":"Opus"},"workspace":{"project_dir":"/work/linux_coding_agents_status_bar"}}' \
  | ./claude-status-bar
```
