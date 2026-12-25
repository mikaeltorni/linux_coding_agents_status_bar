# Status line fields for Claude Code, Codex, Grok and Cline

[Back to the README](../README.md)

Which file each launcher uses, which fields it can show, and how saved selections are reapplied.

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

Codex and Qwen share one Codex-style token catalog and TOML writer (`src/catalog.rs` and `src/tui_config.rs`). Claude Code keeps its custom `claude-status-bar` renderer.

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
