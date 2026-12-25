# Develop and test the coding agents status bar

[Back to the README](../README.md)

Repository dependencies, source layout and checks.

## Repository dependencies

This repository installs and runs **standalone**. It is consumed by `linux_programming_setup` in the master chain; that is a one-way relationship.

See the [public MT Stack project guide](https://github.com/mikaeltorni/mt_stack#related-linux-setup-projects) for standalone installation options.

## Development layout

```text
claude-status-bar              Rust JSON stdin → stdout command (Cargo.toml, src/)
src/bin/status-bar-tools.rs    Entry point for the installer and menu commands
src/tools.rs                   status-bar-tools argument parsing and dispatch
src/render.rs, src/format.rs   Claude Code segments and value formatting
src/catalog.rs                 Fields, labels and defaults for every agent
src/selections.rs              Saved field selections
src/field_menu.rs              Field checklist with live preview
src/preview.rs                 Simulated previews for every agent
src/tui_config.rs              Codex-style [tui] status_line edits
src/claude_settings.rs         Claude settings, trust and segment files
src/component.rs               Install and removal steps for each agent
agent_field_selection.py       Launcher kept for Agent Command Center
installer/components.sh        Agent TUI component manifest
lib/status_bar_install_lib.sh  Functions the installer framework calls
lib/status_bar_menu_hooks.sh   Preview rows in the shared Bash menus
```

Run tests:

```bash
cargo test --quiet
cargo build --locked --release
python3 -m pytest -q
```

Pipe a sample Claude payload:

```bash
echo '{"model":{"display_name":"Opus"},"workspace":{"project_dir":"/work/linux_coding_agents_status_bar"}}' \
  | ./claude-status-bar
```
