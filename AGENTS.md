# Agent guide

## Status bar: apply edits to the installed copy too

The status-line renderer is implemented in `src/` and built as `target/release/claude-status-bar`; the root `claude-status-bar` script launches a build from the checkout. `status-bar-tools` from the same crate handles fields, previews and installation. Claude Code runs the **installed binary** under `~/.claude/`, so source edits need deployment to affect the live bar.

**Always auto-apply**: after editing the renderer or an installed module, immediately sync the installed copy without waiting to be asked — changes are invisible in the live bar until installed. Also make sure any newly added segment id is enabled in `~/.claude/claude-status-bar.conf`, since an existing conf preserves the old segment selection.

```bash
bash install.sh --select claude_tui
```

Then smoke-test the installed copy by piping a sample JSON payload to `~/.claude/claude-status-bar`.

## Agent TUI ownership

This repository owns display setup for the agent TUIs in menu order: Codex (`ca`), Qwen (`qa`), OpenRouter (`oa`), NVIDIA (`na`/`nvi`), Claude Code (`cca`), Grok (`ga`), and Cline (`cla`). Each agent is one top-level component with a `configure_fn` nested field screen and a `config_status_fn` preview snippet.

- **Codex + Qwen + OpenRouter + NVIDIA** share `src/catalog.rs` / `src/tui_config.rs` for `[tui] status_line` TOML upserts. Codex writes both `~/.codex` and `~/.codex-api`.
- **Claude Code** uses `src/render.rs`; segment ids live in its `SEGMENT_IDS`.
- **Grok + Cline** are verify/document-only: no unsupported `config.toml` keys are invented.

Keep these in sync when adding fields:

1. Catalog/labels in `src/catalog.rs`
2. Preview fixtures in `src/preview.rs`
3. Manifest row in `installer/components.sh`
4. Install steps in `src/component.rs`; named wrapper and detection in `lib/status_bar_install_lib.sh`
5. Field tables in `docs/status-line-fields.md`

## Component-based installer

```text
install.sh                     thin delegator
scripts/install_standalone.sh  framework bootstrap + preview menu wrap
lib/status_bar_install_lib.sh  named wrappers and detection for the framework
installer/components.sh        ISC_COMPONENTS manifest
```

`--list-components` and `--list-configurable-components` must stay side-effect free.

## Preview behavior

`src/preview.rs` builds fixture-based preview strings. `lib/status_bar_menu_hooks.sh` registers preview hooks on `cm_render_submenu` and `cm_render_aggregate` (via `status_bar_wrap_component_menu_preview()` in standalone install, and the master sources the same registrar). Preview rows render immediately above the help/footer line so help stays the absolute bottom line (matching the field checklist); the aggregate main-menu preview lists one agent per line. Nested configurators render the same preview while fields are toggled.

## Installer performance

- On targeted updates, use the owner's detection checks to confirm the
  installed Claude renderer and `status-bar-tools`
  are current before reuse. Run setup and recheck missing, stale or uncertain
  prerequisites. Honor explicit updates and reinstalls. Skip unrelated installers.
- Build compatible Rust targets together with one `cargo build --locked`
  per workspace and profile. Let Cargo schedule jobs and reuse its cache.
  Show progress and lock waits on stderr. Keep machine-readable stdout clean.
  Measure link-time optimization costs before changing release settings.
- Check clean, repeated and overlapping installs in isolation. Inspect shared
  build directories and final artifacts. Verify that failed detection or builds
  cannot report stale outputs as successful updates.
