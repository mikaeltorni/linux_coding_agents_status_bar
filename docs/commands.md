# Status bar commands, variables and installer lifecycle

[Back to the README](../README.md)

Reference for `status-bar-tools`, environment variables and `install.sh`.

## `status-bar-tools` command reference

The installed `status-bar-tools` binary (Rust) drives field selections,
previews, TUI config writes, and Claude settings wiring. Unknown commands
exit 2 with a usage line on stderr. Commands also print diagnostic lines on stderr,
so read results from stdout only. `field configure` and the status line itself
print no diagnostics.

| Command | Effect |
| --- | --- |
| `status-bar-tools component install AGENT HOME` | Install one agent's status line in that home. |
| `status-bar-tools component uninstall AGENT HOME` | Remove what that install added. |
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
(mode 0755, Rust binary) and
`~/.claude/settings.json` gets a `statusLine` entry pointing at it; the
selected segments live in `~/.claude/claude-status-bar.conf`. Codex-style
agents get `[tui] status_line = [...]` in their `config.toml`
(`~/.codex/config.toml`, `~/.codex-qwen/config.toml`,
`~/.codex-openrouter/config.toml`, `~/.codex-nvidia/config.toml`; `ca` uses
`~/.codex-api/config.toml`).

## Environment variables

All of these are optional. The installer prints a notice, including the value,
when a `CAS_` variable is already set in your shell, a shell startup file,
`/etc/environment` or your systemd user session.

| Variable | Default | What it does |
| --- | --- | --- |
| `CAS_SEGMENTS` | the config file | Comma-separated Claude segments to show. Names that are not [segment names](status-line-fields.md#claude-code-segments) are ignored |
| `CAS_CONFIG` | `claude-status-bar.conf` beside the installed program, normally in `~/.claude/` | Claude segment list: one name per line, `#` starts a comment |
| `CAS_STATE_DIR` | `.state/` beside the installed program | Where Claude session token counts are kept |
| `TARGET_USER` | `$SUDO_USER`, then `$USER` | User whose agent settings the installer changes |
| `TARGET_HOME` | that user's home directory | Alternative home directory for the installation |

Set `CAS_` variables in the shell that starts Claude Code, then start a new
session. Set `TARGET_` variables in front of the install command.

Installing or reconfiguring `claude_tui` rewrites the segment list from your
saved field choices. Change fields in the menu, not in the file, if you want them
to survive an update.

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
or Claude Code's `statusLine` key plus the installed `claude-status-bar` script under `~/.claude`. Your own segment configuration
(`~/.claude/claude-status-bar.conf`) and every unrelated setting are left in
place. Grok and Cline render natively from their own CLIs, so their uninstall is
a reported no-op. Uninstalling a component that was never installed is safe.

To delete the saved choices and Claude segment list as well, run this after
uninstalling every component. It cannot be undone:

```bash
rm -f ~/.config/claude_code_status_bar/field-selections.json ~/.claude/claude-status-bar.conf
```

After editing the Claude renderer, sync the installed copy:

```bash
bash install.sh --select claude_tui
```
