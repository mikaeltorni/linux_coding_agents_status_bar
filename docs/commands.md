# Status bar commands, variables and installer lifecycle

[Back to the README](../README.md)

Reference for `status-bar-tools`, environment variables and `install.sh`.

## `status-bar-tools` command reference

The installed `status-bar-tools` binary (Rust) drives field selections,
previews, TUI config writes, and Claude settings wiring. Unknown commands
exit 2 with a usage line on stderr.

| Command | Effect |
| --- | --- |
| `status-bar-tools field path [HOME]` | Print the field-selection file path (`~/.config/claude_code_status_bar/field-selections.json`). |
| `status-bar-tools field init [HOME]` | Create the default selection file. |
| `status-bar-tools field migrate [PATH]` | Migrate an older selection file in place. |
| `status-bar-tools field configure AGENT [HOME]` | Open the nested checklist for one agent. |
| `status-bar-tools field get AGENT [PATH]` | Print one agent's current selection. |
| `status-bar-tools field toml-array AGENT [HOME]` | Print the selection as a TOML array (used by ACC's `agent_field_selection.py`). |
| `status-bar-tools preview component ID [HOME]` | Render a simulated status line for one component. |
| `status-bar-tools preview aggregate [HOME]` | Render all selected agents' lines. |
| `status-bar-tools tui write CONFIG [TOKENS…]` | Write a `[tui] status_line` token list into a Codex-style `config.toml`; omits tokens → Codex defaults. |
| `status-bar-tools tui read CONFIG` / `tui remove CONFIG` | Read or clear the `status_line` key. |
| `status-bar-tools segment CONFIG JSON_IDS` | Write Claude segment ids into the status-bar config. |
| `status-bar-tools config init PATH` | Create a default status-bar config file. |
| `status-bar-tools settings SETTINGS SCRIPT` | Wire `statusLine` in a Claude `settings.json` to the renderer script. |
| `status-bar-tools settings --remove SETTINGS` | Remove the `statusLine` wiring. |
| `status-bar-tools settings --ensure-trust CLAUDE_JSON PROJECT` | Mark a project as trusted in `~/.claude.json` (the bar stays blank without trust). |
| `status-bar-tools settings --ensure-known-trust CLAUDE_JSON` | Ensure the trust-dialog-accepted marker. |

For Claude Code the renderer is installed as `~/.claude/claude-status-bar`
(mode 0755, Rust binary with its Python modules beside it) and
`~/.claude/settings.json` gets a `statusLine` entry pointing at it; the
selected segments live in `~/.claude/claude-status-bar.conf`. Codex-style
agents get `[tui] status_line = [...]` in their `config.toml`
(`~/.codex/config.toml`, `~/.codex-qwen/config.toml`,
`~/.codex-openrouter/config.toml`, `~/.codex-nvidia/config.toml`; `ca` uses
`~/.codex-api/config.toml`).

## Environment variables

All environment variables owned by this repository use the `CAS_` prefix
(**C**oding **A**gents **S**tatus bar). `scripts/install_standalone.sh` prints
a notice on mutating runs when any of them is already set in the current
environment, a shell rc file, `/etc/environment`, or the systemd user
environment.

| Variable | Meaning | Default | Read / written |
| --- | --- | --- | --- |
| `CAS_DEBUG` | `0`/`false`/`no` disables the Python status-bar debug logging | `1` (enabled) | read by `status_bar_logging.py` (was `CLAUDE_STATUS_BAR_DEBUG`) |
| `CAS_SEGMENTS` | Explicit status-line segment list for the renderer | config file | read by `src/render.rs` (was `CLAUDE_STATUS_BAR_SEGMENTS`) |
| `CAS_CONFIG` | Explicit config file path for the renderer | default config path | read by `src/render.rs` (was `CLAUDE_STATUS_BAR_CONFIG`) |
| `CAS_STATE_DIR` | Directory for Claude session token counts | `.state/` beside the installed `claude-status-bar` binary | read by `src/main.rs` (was `CLAUDE_STATUS_BAR_STATE_DIR`) |
| `CAS_REPO_DIR` | Repository checkout used by the menu preview hooks | auto-detected under `~/projects` | read by `lib/status_bar_menu_hooks.sh`, set by `lib/status_bar_install_lib.sh` (was `STATUS_BAR_REPO_DIR`) |
| `CAS_MENU_HOOKS_REGISTERED` | Source guard so the menu hooks register once | unset | read by `lib/status_bar_menu_hooks.sh` (was `STATUS_BAR_MENU_HOOKS_REGISTERED`) |

Not owned by this repository (kept as-is): `TARGET_HOME` / `TARGET_USER` /
`REPO_DIR` (installer-framework variables), `PROJECTS_DIR` (stack-level
projects root), `CLAUDE_CODE_STATUS_BAR_DIR` (cross-repo variable read by
linux_agent_command_center), and generic system variables (`PATH`, `HOME`,
`XDG_*`, …).

## Installer lifecycle

Run these commands from this checkout. The component IDs printed by discovery
are the same IDs used by the terminal menu and programmatic actions.

| Command | Behavior |
| --- | --- |
| `bash install.sh` | Open component selection on a terminal; use the default/config selection otherwise. |
| `bash install.sh --help` | Show accepted options (`-h` is equivalent). |
| `bash install.sh --list-components` | Print component IDs, labels and defaults. |
| `bash install.sh --default` | Apply default-on components. |
| `bash install.sh --all` | Apply every component. |
| `bash install.sh --select ID,...` | Apply exactly the named components. |
| `bash install.sh --reconfigure ID,...` | Reapply those components through the same install operations. |
| `bash install.sh --uninstall ID,...` | Run the selected removal operations. |
| `bash install.sh --detect` | Print `ID<TAB>installed` or `ID<TAB>absent`. |
| `bash install.sh --export-selection` | Print selection JSON without applying it. |

The shared interface also accepts `--config NAME` (an installation JSON name
or path) and `--auth` (explicit permission for authenticated component actions).
`--config=NAME`, `--select=ID,...`, `--reconfigure=ID,...`,
`--uninstall=ID,...` and `--configure-component=ID` are equivalent forms.
Advanced discovery is available through `--list-configurable-components`,
`--list-select-configure-components` and `--list-component-config-values`;
`--configure-component ID` opens an available nested screen. Atomic owners
return empty advanced listings and reject unavailable nested configuration.

Explicit `--select ""` selects no optional components; a defined mandatory core
or installation preflight still runs. `--uninstall ""` is a no-op. Unknown or
duplicate IDs, missing operands and conflicting modes reject before component
installation/removal. Help, discovery, detection and export perform no installation.
Cancelling the component menu performs no install/removal. Configuration screens
may save their own settings when explicitly accepted.

The shared terminal screen uses arrows to move, Space to toggle, Enter to
apply and `q`/Escape to cancel; installed components support `u` for removal.
A right-arrow detail action appears where the owner provides configuration.
Removal-only selections skip core installation.

The licensed `.installer-support/` package is generated by
`linux_installation_scripts_functions`; `manifest.json` records provenance and
SHA-256 hashes, and `LICENSE.md` retains the MIT grant. It is a shared library
subset, not an application checkout. The default bootstrap requires no private
download or sibling repository. Explicit `ISC_COMPONENT_LIB_DIR` /
`ISC_FUNCTIONS_DIR` overrides remain available for development and the old setup
chain. Regenerate support from its owner rather than editing copies. Bash and
Python 3 are needed for this library; project build/runtime requirements above
still apply.

For example, inspect IDs first, then use the same ID with either interface:

```bash
bash install.sh --list-components
bash install.sh --select codex_tui
bash install.sh --detect
bash install.sh --uninstall codex_tui
```

## Uninstall behavior

Every component is individually removable — nothing here is a one-way install:

```bash
# Remove one or more agent displays
bash install.sh --uninstall codex_tui,claude_tui
```

Each uninstall removes **only** what this repo added: the `[tui] status_line`
assignment in the Codex-style `config.toml` (all other keys, comments and
tables are preserved byte-for-byte, and a `[tui]` table left empty is dropped),
or Claude Code's `statusLine` key plus the installed `claude-status-bar` script
and its Python modules under `~/.claude`. Your own segment configuration
(`~/.claude/claude-status-bar.conf`) and every unrelated setting are left in
place. Grok and Cline render natively from their own CLIs, so their uninstall is
a reported no-op. Uninstalling a component that was never installed is safe.

| Variable | Default | Purpose |
| -------- | ------- | ------- |
| `TARGET_USER` | `$SUDO_USER` or `$USER` | User whose agent homes are configured |
| `TARGET_HOME` | target user's home | Override for clean-home tests |

After editing the Claude renderer, sync the installed copy:

```bash
bash install.sh --select claude_tui
```
