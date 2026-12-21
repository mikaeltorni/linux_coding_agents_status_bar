# Linux Coding Agents Status Bar — Terminal status line toolkit

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

Each selected display uses its matching coding-agent CLI. Mt_stack checks for the CLI and asks the [CLI setup installer](https://github.com/mikaeltorni/linux_codex_claude_code_setup) to install a missing one before applying the display. Qwen and OpenRouter use their corresponding provider launchers, and the NVIDIA display configures a Codex profile.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_coding_agents_status_bar)](https://github.com/mikaeltorni/linux_coding_agents_status_bar/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_coding_agents_status_bar)](https://github.com/mikaeltorni/linux_coding_agents_status_bar/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_coding_agents_status_bar)](https://github.com/mikaeltorni/linux_coding_agents_status_bar/issues)

Linux Coding Agents Status Bar configures terminal status lines for Claude Code and Codex launchers on Ubuntu and previews the native terminal displays of Grok and Cline.

Use it for status fields inside the coding terminal. For usage across sessions on the desktop, see the [GNOME panel rate-limit monitor](https://github.com/mikaeltorni/linux_taskbar_agentic_coding_cli_status_bar).

[Installation guide](#installation) · [MT Stack project guide](https://github.com/mikaeltorni/mt_stack#related-linux-setup-projects) · [FAQ](#frequently-asked-questions) · [MIT License](LICENSE.md)

## Inspect the installer components

On Ubuntu, list the installer components and their defaults before choosing what to install.

```bash
git clone https://github.com/mikaeltorni/linux_coding_agents_status_bar.git
cd linux_coding_agents_status_bar
bash install.sh --list-components
```

The catalog gives the component ID, label, and default state for each selection.

![Terminal output from the installer query, showing component IDs, labels and default states.](docs/component-catalog.png)

A shared **agent TUI display** repository for the coding-agent CLIs used in this setup chain. Despite the repository name, it owns status-bar and rich-TUI configuration for **Codex**, **Qwen (local Codex)**, **OpenRouter Codex**, **NVIDIA Codex**, **Claude Code**, **Grok**, and **Cline** — not Claude Code alone.

The master installer runs this repository immediately after the CLI installer. Its component menu lists the agents in this order:

1. **Codex** (`codex_tui`) — `ca`
2. **Qwen (local Codex)** (`qwen_tui`) — `qa`
3. **OpenRouter (Codex)** (`openrouter_tui`) — `oa`
4. **NVIDIA (Codex)** (`nvidia_tui`) — `na` / `nvi`
5. **Claude Code** (`claude_tui`) — `cca`
6. **Grok** (`grok_tui`) — `ga`
7. **Cline** (`cline_tui`) — `cla`

Press **RIGHT** on any row to open a nested field checklist. A **simulated status-bar preview** appears at the bottom of that screen and on the main component menu while a row is highlighted.

## Launcher and config-path mapping

| Agent | ACC / launcher | Status/TUI config written by this repo |
| ----- | -------------- | ---------------------------------------- |
| Codex | `ca` | `~/.codex/config.toml` **and** `~/.codex-api/config.toml` (`[tui] status_line`) |
| Qwen (local Codex) | `qa` | `~/.codex-qwen/config.toml` (`[tui] status_line`) |
| OpenRouter (Codex) | `oa` | `~/.codex-openrouter/config.toml` (`[tui] status_line`) |
| NVIDIA (Codex) | `na` / `nvi` | `~/.codex-nvidia/config.toml` (`[tui] status_line`) |
| Claude Code | `cca` | `~/.claude/claude-status-bar.conf` + `statusLine` in `~/.claude/settings.json` |
| Grok | `ga` | Native rich TUI only — **no** writable `status_line` key in `~/.grok/config.toml` |
| Cline | `cla` | Native rich TUI only — **no** external status-line settings API |

Field selections are staged in `~/.config/claude_code_status_bar/field-selections.json` and applied on install/reconfigure.

### Setup-chain ordering and ACC coordination

The master installer runs **`linux_coding_agents_status_bar` before `linux_agent_command_center`**. ACC’s Local Codex (`qa`) refresh regenerates `~/.codex-qwen/config.toml`; it now reads `[tui] status_line` from `field-selections.json` when that file exists (via `agent_field_selection.py toml-array qwen`). ACC **postflight** also re-runs `linux_coding_agents_status_bar/install.sh --select codex_tui,qwen_tui` so `ca` (`~/.codex-api`) and `qa` homes stay aligned after ACC creates or refreshes them.

If you change field selections after an ACC install, re-apply with:

```bash
bash ~/projects/linux_coding_agents_status_bar/install.sh --select codex_tui,qwen_tui
```

—or re-run `linux_agent_command_center/install.sh` (postflight performs the same re-apply).

`ca` and the default `~/.codex` home intentionally share the **same** Codex `status_line` selection; `~/.codex-api` receives only the `[tui]` upsert (other keys are owned by ACC/plugin setup).

Codex and Qwen share one Codex-style token catalog and TOML writer (`agent_tui_catalog.py`). Claude Code keeps its custom `claude-status-bar` renderer.

## Codex / Qwen field tokens

These map to `[tui] status_line` in Codex-style `config.toml` files (documented in the [Codex config reference](https://developers.openai.com/codex/config-reference)):

| Token | Label |
| ----- | ----- |
| `model-with-reasoning` | Model + reasoning effort |
| `current-dir` | Current directory (active worktree) |
| `context-remaining` | Context remaining |
| `five-hour-limit` | 5-hour rate limit |
| `weekly-limit` | Weekly rate limit |
| `run-state` | Run state |
| `context-used` | Context used |
| `codex-version` | Codex version |
| `pull-request-number` | Pull request number |
| `branch-changes` | Branch changes |
| `used-tokens` | Used tokens |
| `total-input-tokens` | Total input tokens |
| `total-output-tokens` | Total output tokens |

> **Removed from the Codex status line:** the project-root basename
> (`project-name`) and the Git branch (`git-branch`) are no longer part of the
> Codex TUI status line — neither token is selectable anymore — so the active
> worktree identity (`current-dir`) stays uncluttered. This affects only the
> Codex-style instances (Codex, Qwen, OpenRouter, NVIDIA). Claude Code's
> `project` segment is unchanged.

**Default Codex selection:** `model-with-reasoning`, `current-dir`,
`context-remaining`, `branch-changes`, `used-tokens`, `total-input-tokens`, and
`total-output-tokens`. The active worktree is shown by `current-dir` (the
worktree directory path), which distinguishes linked worktrees from one
another. The project-root basename (`project-name`) and the Git branch
(`git-branch`) are no longer part of the status line (neither is selectable), so
the worktree identity stays uncluttered. The rate-limit, run-state, context-used,
version, and pull-request fields remain selectable but are off by default.

**Default Qwen selection:** the same rich default as Codex, with the active
worktree shown via `current-dir`; no inline project-root basename or branch.

Per-agent defaults and targets:

| Agent | Component | `config.toml` written | Default tokens |
| --- | --- | --- | --- |
| Codex (`ca`) | `codex_tui` | `~/.codex/config.toml` + `~/.codex-api/config.toml` | the 7-token default above |
| Qwen local (`qa`) | `qwen_tui` | `~/.codex-qwen/config.toml` | same as Codex |
| OpenRouter (`oa`) | `openrouter_tui` | `~/.codex-openrouter/config.toml` | same as Codex |
| NVIDIA (`na`/`nvi`) | `nvidia_tui` | `~/.codex-nvidia/config.toml` | same as Codex |
| Claude Code (`cca`) | `claude_tui` | `~/.claude/claude-status-bar.conf` + `statusLine` | 6 of 8 segments |
| Grok / Cline | `grok_tui` / `cline_tui` | none (native TUI; verify-only) | n/a |

Selections persist in `~/.config/claude_code_status_bar/field-selections.json`.

## Claude Code segments

Claude Code invokes a status-line command with a JSON payload on stdin and renders the first stdout line in the bottom bar. This repository provides that command plus segment selection.

```
Opus · low | linux_coding_agents_status_bar | 63.2k/200.0k (31%) | 5h:90% (~2h13m) | wk:60% (Sat 22:22) | +120/-8 | $1.42
```

| Segment | Component id | Source field | Example |
| ------- | ------------ | ------------ | ------- |
| Model + effort | `model` | `model.display_name`, `effort.level` | `Opus · low` |
| Repository name | `project` | `workspace.project_dir` / `cwd` | `linux_coding_agents_status_bar` |
| Context window | `context` | `context_window.*` | `63.2k/200.0k (31%)` |
| 5-hour rate limit | `five_hour` | `rate_limits.five_hour` | `5h:90% (~2h13m)` |
| Weekly rate limit | `weekly` | `rate_limits.seven_day` | `wk:60% (Sat 22:22)` |
| Diff line count | `diff` | `cost.total_lines_added/removed` | `+120/-8` |
| Token counts | `tokens` | `total_input_tokens` / `total_output_tokens` | `63.2k in` |
| Total session cost | `cost` | `cost.total_cost_usd` | `$1.42` |

Eight segments exist (`model`, `project`, `context`, `five_hour`, `weekly`,
`diff`, `tokens`, `cost`). Without a `~/.claude/claude-status-bar.conf` all
eight render; the installer's default selection
(`status-bar-tools tui write` without tokens) enables six — `model`, `project`,
`context`, `diff`, `tokens`, `cost` — leaving `five_hour` and `weekly` off.

The wiring written into `~/.claude/settings.json` is:

```json
"statusLine": { "type": "command", "command": "~/.claude/claude-status-bar", "refreshInterval": 5 }
```

Claude Code runs that command with a JSON payload on **stdin** (fields:
`model.display_name`, `effort.level`, `workspace.project_dir`, `cwd`,
`context_window.*`, `rate_limits.five_hour` / `rate_limits.seven_day`,
`cost.total_cost_usd`, `cost.total_lines_added` / `total_lines_removed`,
`total_input_tokens`, `total_output_tokens`) and renders the renderer's first
stdout line. Workspace trust (`~/.claude.json`) must be accepted or Claude
skips `statusLine` entirely — `status-bar-tools settings --ensure-trust` /
`--ensure-known-trust` handle that marker.

## Grok and Cline (native display)

Grok and Cline ship rich native terminal displays. This installer **verifies** the CLI is present and documents the native elements in the nested checklist (preview-only toggles — nothing is written to unsupported upstream keys):

**Grok reference fields:** model, working-directory, session-state, context-usage, tool-activity.

**Cline reference fields:** model, workspace, context-window, session-cost, diff-stats.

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
| `CAS_STATE_DIR` | State directory override for `status-bar-tools` | `~/.local/state/…` | read by `src/main.rs` (was `CLAUDE_STATUS_BAR_STATE_DIR`) |
| `CAS_REPO_DIR` | Repository checkout used by the menu preview hooks | auto-detected under `~/projects` | read by `lib/status_bar_menu_hooks.sh`, set by `lib/status_bar_install_lib.sh` (was `STATUS_BAR_REPO_DIR`) |
| `CAS_MENU_HOOKS_REGISTERED` | Source guard so the menu hooks register once | unset | read by `lib/status_bar_menu_hooks.sh` (was `STATUS_BAR_MENU_HOOKS_REGISTERED`) |

Not owned by this repository (kept as-is): `TARGET_HOME` / `TARGET_USER` /
`REPO_DIR` (installer-framework variables), `PROJECTS_DIR` (stack-level
projects root), `CLAUDE_CODE_STATUS_BAR_DIR` (cross-repo variable read by
linux_agent_command_center), and generic system variables (`PATH`, `HOME`,
`XDG_*`, …).

## Installation

```bash
# Interactive component menu with live previews
bash install.sh

# Install every default-on agent display
bash install.sh --default

# Install every component
bash install.sh --all

# Install or reconfigure specific agents
bash install.sh --select codex_tui,claude_tui

# Open one nested field screen non-interactively (TTY required for toggles)
bash install.sh --configure-component codex_tui

# List components (id<TAB>label<TAB>default[<TAB>section])
bash install.sh --list-components

# List nested configurators
bash install.sh --list-configurable-components

# Install for another user (clean-install chain under sudo)
sudo bash install.sh --default
```

### Uninstalling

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

### Troubleshooting: blank Claude status line

Claude Code **does not run** the `statusLine` command when workspace trust has
not been accepted for that project's git root (parent-folder trust does not
cross into a separate repository). The installed script never gets stdin, so the
bottom bar only shows `bypass permissions on`.

The installer marks every existing path under `~/.claude.json` → `projects` as
trusted (`hasTrustDialogAccepted: true`) when you install/reconfigure
`claude_tui`. For a single new repo without reinstalling:

```bash
python3 ~/.claude/status_bar_install.py --ensure-trust ~/.claude.json /path/to/repo
```

Then continue the session (or start a new one) so the bar refreshes. Smoke-test
the installed entry point:

```bash
printf '%s' '{"model":{"display_name":"Opus"},"context_window":{"total_input_tokens":1000,"context_window_size":200000,"used_percentage":1}}' \
  | ~/.claude/claude-status-bar
```

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64). with tmux and Kitty.
- tmux (the status lines render inside tmux panes and windows), a bash installer, Python 3 for the field configurator/TUI and the pytest suite, and a Rust toolchain (cargo) for the native helper binaries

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

## Frequently asked questions

### Which agents have configurable status lines?

The installer configures Claude Code and Codex-based launchers, including local Qwen, OpenRouter, and NVIDIA variants. The component catalog also has native-display entries for Grok and Cline.

### Can I preview the fields before installing them?

Open an agent's component configuration screen to preview its status line with sample data. Different Codex launchers can use different field selections.

### Where is the Claude Code renderer installed?

The Claude Code component installs a native renderer under the user's Claude configuration directory. Claude Code feeds it status data as JSON.

### What does the Codex installer change?

The Codex components update the status_line entry in the corresponding launcher's TOML configuration. The launcher mapping below identifies the affected files.

### What should I check if the Claude Code status line is blank?

Check the installed renderer and the paths in Claude Code settings. The troubleshooting section shows how to distinguish a missing renderer from a settings or input problem.

## License

See [LICENSE.md](LICENSE.md).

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
