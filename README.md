# Linux Coding Agents Status Bar — Terminal status line toolkit

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

Linux Coding Agents Status Bar configures terminal status lines for Claude Code and Codex launchers on Ubuntu and previews the native terminal displays of Grok and Cline.

A status line is the row of details at the bottom of a coding CLI: model, folder, remaining limits and similar. This project lets you choose those fields once in a menu with a live preview. It is for Ubuntu users who run one or more coding agents in a terminal.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_coding_agents_status_bar)](https://github.com/mikaeltorni/linux_coding_agents_status_bar/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_coding_agents_status_bar)](https://github.com/mikaeltorni/linux_coding_agents_status_bar/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_coding_agents_status_bar)](https://github.com/mikaeltorni/linux_coding_agents_status_bar/issues)

[Install](#installation) · [Usage](#choose-status-line-fields) · [Configuration](#configuration-and-environment-variables) · [Troubleshooting](#troubleshooting-a-blank-claude-code-status-line) · [FAQ](#frequently-asked-questions) · [MIT License](LICENSE.md)

## Terminal status line features

- Shows model, context use, five-hour and weekly limits, changed lines, tokens and session cost in Claude Code.
- Sets the built-in Codex status line for the main Codex launcher and its Qwen, OpenRouter and NVIDIA variants.
- Previews simulated status lines while you pick fields.
- Shows which native displays Grok and Cline provide, without changing their settings.
- Installs and removes each agent separately and leaves unrelated settings in place.

It works inside the terminal. To see limits across sessions on the desktop, use the [GNOME panel rate-limit monitor](https://github.com/mikaeltorni/linux_taskbar_agentic_coding_cli_status_bar).

## Requirements

- **Operating system:** tested on Ubuntu 24.04.5 LTS (x86_64) with tmux and Kitty.
- **Tools:** Bash, Python 3 and a Rust toolchain with `cargo`. If `cargo` is missing, the installer downloads Rust into your home directory with `curl`. `tmux` is needed only if you run agents in tmux windows.
- **Accounts:** the coding CLI for each status line you select, already set up. This project needs no keys of its own.

Each selected display uses its matching coding-agent CLI. Mt_stack checks for the CLI and asks the [CLI setup installer](https://github.com/mikaeltorni/linux_codex_claude_code_setup) to install a missing one before applying the display. Qwen and OpenRouter use their corresponding provider launchers, and the NVIDIA display configures a Codex profile.

## Inspect the installer components

```bash
git clone https://github.com/mikaeltorni/linux_coding_agents_status_bar.git
cd linux_coding_agents_status_bar
bash install.sh --list-components
```

![Terminal output from the installer query, showing component IDs, labels and default states.](docs/component-catalog.png)

All components are on by default. The launcher names are short commands from Agent Command Center (ACC), an optional companion project.

| Component | Agent and launcher | What it configures |
| --- | --- | --- |
| `codex_tui` | Codex (`ca`) | `~/.codex/config.toml` and `~/.codex-api/config.toml` |
| `qwen_tui` | Qwen, local Codex (`qa`) | `~/.codex-qwen/config.toml` |
| `openrouter_tui` | OpenRouter Codex (`oa`) | `~/.codex-openrouter/config.toml` |
| `nvidia_tui` | NVIDIA Codex (`na`, `nvi`) | `~/.codex-nvidia/config.toml` |
| `claude_tui` | Claude Code (`cca`) | `~/.claude/settings.json` and `~/.claude/claude-status-bar.conf` |
| `grok_tui` | Grok (`ga`) | Nothing; Grok's display is native |
| `cline_tui` | Cline (`cla`) | Nothing; Cline's display is native |

## Installation

From the checkout above, install only the agents you use:

```bash
bash install.sh --select codex_tui,claude_tui
```

Or open the interactive menu with `bash install.sh`, or install every default with `bash install.sh --default`.

You can also install through [MT Stack](https://github.com/mikaeltorni/mt_stack). From an MT Stack checkout, preview the commands first:

```bash
bash install.sh --select linux_coding_agents_status_bar --dry-run
```

Run the installer as your normal user, without `sudo`. It changes only the files in the component table above and saves your field choices. For Claude Code it also copies the status line program into `~/.claude` and marks the projects already listed in `~/.claude.json` as trusted. Start a new agent session to see the result; you do not need to log out or restart.

### Verify, update or uninstall status lines

```bash
# Verify
bash install.sh --detect

# Update
git pull
bash install.sh --reconfigure codex_tui,claude_tui

# Remove
bash install.sh --uninstall codex_tui,claude_tui
```

After `git pull`, reconfigure every agent you use, because the installed copies do not update by themselves. Uninstalling removes only what this project added. Your saved Claude segment list and other CLI settings stay; the [command reference](docs/commands.md#uninstall-behavior) shows how to delete the rest.

## Choose status line fields

In the interactive menu, press **Right** on an agent to open its field checklist, **Space** to toggle a field and **Enter** to apply. To open one agent's checklist directly:

```bash
bash install.sh --configure-component claude_tui
```

Then start a new session of that agent. A Claude Code status line can look like this:

```text
Opus · low | linux_coding_agents_status_bar | 63.2k/200.0k (31%) | 5h:90% (~2h13m) | wk:60% (Sat 22:22) | +120/-8 | $1.42
```

The [status line field guide](docs/status-line-fields.md) lists every field and default. The [command reference](docs/commands.md) covers `status-bar-tools` and all installer options.

## Configuration and environment variables

Field choices are saved in `~/.config/claude_code_status_bar/field-selections.json` and applied when you install or reconfigure. Use the menu for normal changes. These optional variables override the defaults. Set the `CAS_` ones in the shell that starts Claude Code, for example `CAS_SEGMENTS=model,context claude`. Set the `TARGET_` ones when you run the installer:

| Variable | Default | What it does |
| --- | --- | --- |
| `CAS_SEGMENTS` | the config file | Comma-separated Claude segments to show, such as `model,context`. See the [segment names](docs/status-line-fields.md#claude-code-segments) |
| `CAS_CONFIG` | `claude-status-bar.conf` beside the installed binary | Claude segment config file |
| `CAS_STATE_DIR` | `.state/` beside the installed binary | Where Claude session token counts are kept |
| `CAS_DEBUG` | `1` | Set to `0`, `false` or `no` to turn off the Python tools' debug log |
| `TARGET_USER` | `$SUDO_USER`, then `$USER` | User whose agent settings are changed |
| `TARGET_HOME` | that user's home directory | Alternative home directory for the installation |

The [environment reference](docs/commands.md#environment-variables) has more detail on each one.

## Troubleshooting a blank Claude Code status line

Claude Code does not run the status line until you trust the project folder, so you may see only `bypass permissions on`. The installer trusts the projects already listed in `~/.claude.json`. For a new repository, run:

```bash
python3 ~/.claude/status_bar_install.py --ensure-trust ~/.claude.json /path/to/repo
```

Then continue or restart the session. Trusting a parent folder does not cover a separate Git repository inside it. To test the installed renderer itself:

```bash
printf '%s' '{"model":{"display_name":"Opus"},"context_window":{"total_input_tokens":1000,"context_window_size":200000,"used_percentage":1}}' \
  | ~/.claude/claude-status-bar
```

## Frequently asked questions

### Which agents have configurable status lines?

Claude Code and the Codex-based launchers: Codex, local Qwen, OpenRouter and NVIDIA. Grok and Cline appear in the catalog, but their displays are native and this project does not change them.

### Can I preview the fields before installing them?

Yes. Open an agent's checklist to see its status line with sample data. Each launcher can have its own selection.

### Where is the Claude Code renderer installed?

The program is `~/.claude/claude-status-bar`. Claude Code sends it session data as JSON, and it prints one line.

### What does the Codex installer change?

It updates the status line entry in each selected launcher's TOML configuration. Other keys and comments remain. The component table above lists the files.

### What should I check if the Claude Code status line is blank?

Check that the project folder is trusted, then run the renderer test in the troubleshooting section. If the test prints a line, the renderer works and the cause is trust or the `statusLine` entry in `~/.claude/settings.json`.

## Related projects and development

All of these are optional; the status lines work without them.

- [Linux Codex Claude Code Setup](https://github.com/mikaeltorni/linux_codex_claude_code_setup) installs the coding CLIs and their provider launchers.
- [Linux Agent Command Center](https://github.com/mikaeltorni/linux_agent_command_center) adds the short launcher commands, such as `ca` and `cca`, and agent monitoring.
- [Linux Taskbar Agentic Coding CLI Status Bar](https://github.com/mikaeltorni/linux_taskbar_agentic_coding_cli_status_bar) shows usage limits in the GNOME panel.
- [MT Stack project guide](https://github.com/mikaeltorni/mt_stack#related-linux-setup-projects) lists the other Linux setup projects.

For source layout and tests, read the [development guide](docs/development.md).

## License

Released under the [MIT License](LICENSE.md). It is provided without warranty; see the [disclaimer](DISCLAIMER.md).
