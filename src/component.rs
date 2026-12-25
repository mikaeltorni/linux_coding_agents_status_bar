//! Install and remove one agent's status line in a target home.

use crate::claude_settings::{remove_settings, trust_known, wire_settings, write_segments};
use crate::files::install_program;
use crate::selections::{fields_for, init_fields, migrate, selection_path};
use crate::tui_config::{remove_tui, write_tui};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, Stdio};

/// Python modules that releases before the Rust tools copied into `~/.claude`.
const OLD_MODULES: [&str; 5] = [
    "status_bar_format.py",
    "status_bar_render.py",
    "status_bar_logging.py",
    "status_bar_config.py",
    "status_bar_install.py",
];

/// One agent that runs Codex with its own configuration directories.
struct CodexHome {
    dirs: &'static [&'static str],
    name: &'static str,
    installed: &'static str,
    removed: &'static str,
}

/// Find the Codex-style homes one agent owns.
/// Parameters: agent - normalized agent.
/// Returns: its directories and message texts, or None for other agents.
fn codex_home(agent: &str) -> Option<CodexHome> {
    eprintln!("agent={agent}");
    let (dirs, name, installed, removed): (&[&str], _, _, _) = match agent {
        "codex" => (&[".codex", ".codex-api"], "Codex", "~/.codex and ~/.codex-api for ca", "~/.codex and ~/.codex-api"),
        "qwen" => (&[".codex-qwen"], "Qwen (local Codex)", "~/.codex-qwen for qa", "~/.codex-qwen"),
        "openrouter" => (&[".codex-openrouter"], "OpenRouter (Codex)", "~/.codex-openrouter for oa", "~/.codex-openrouter"),
        "nvidia" => (&[".codex-nvidia"], "NVIDIA (Codex)", "~/.codex-nvidia for na", "~/.codex-nvidia"),
        _ => {
            eprintln!("None");
            return None;
        }
    };
    eprintln!("dirs={dirs:?}");
    Some(CodexHome { dirs, name, installed, removed })
}

/// Install one agent's status line.
/// Parameters: agent - normalized agent; home - target user's home.
/// Returns: a message for the user, or an error.
pub(crate) fn install_component(agent: &str, home: &Path) -> Result<String, String> {
    eprintln!("agent={agent} home={}", home.display());
    let result = match (codex_home(agent), agent) {
        (Some(codex), _) => install_codex(agent, &codex, home),
        (None, "claude") => install_claude(home),
        (None, "grok") => Ok(native_message("Grok", "grok", "~/.grok for ga", "ga")),
        _ => Ok(native_message("Cline", "cline", "cla", "cla")),
    };
    eprintln!("{result:?}");
    result
}

/// Remove only what installing one agent added.
/// Parameters: agent - normalized agent; home - target user's home.
/// Returns: a message for the user, or an error; a missing install succeeds.
pub(crate) fn uninstall_component(agent: &str, home: &Path) -> Result<String, String> {
    eprintln!("agent={agent} home={}", home.display());
    let result = match (codex_home(agent), agent) {
        (Some(codex), _) => uninstall_codex(&codex, home),
        (None, "claude") => uninstall_claude(home),
        _ => {
            let name = if agent == "grok" { "Grok" } else { "Cline" };
            Ok(format!("{name} TUI is native to the {name} CLI; nothing installed by this repo to remove\n"))
        }
    };
    eprintln!("{result:?}");
    result
}

/// Write one agent's saved fields to its TOML files.
/// Parameters: agent - normalized agent; codex - owned homes; home - target home.
/// Returns: a message for the user, or an error.
fn install_codex(agent: &str, codex: &CodexHome, home: &Path) -> Result<String, String> {
    eprintln!("agent={agent} dirs={:?} home={}", codex.dirs, home.display());
    let home_text = home.to_str();
    let selections = selection_path(home_text);
    // Agent Command Center and later runs share the file that Codex creates.
    if agent == "codex" && !selections.exists() {
        init_fields(home_text)?;
    }
    migrate(&selections)?;
    let fields = fields_for(agent, &selections);
    for dir in codex.dirs {
        write_tui(&home.join(dir).join("config.toml"), &fields)?;
    }
    eprintln!("fields={fields:?}");
    Ok(format!("Configured {} native TUI status bar ({})\n", codex.name, codex.installed))
}

/// Remove the status line from one agent's TOML files.
/// Parameters: codex - owned homes; home - target home.
/// Returns: a message for the user, or an error.
fn uninstall_codex(codex: &CodexHome, home: &Path) -> Result<String, String> {
    eprintln!("dirs={:?} home={}", codex.dirs, home.display());
    for dir in codex.dirs {
        remove_tui(&home.join(dir).join("config.toml"))?;
    }
    eprintln!("removed={}", codex.removed);
    Ok(format!("Removed {} TUI status bar wiring ({})\n", codex.name, codex.removed))
}

/// Install the renderer beside its segment list and wire it into Claude Code.
/// Parameters: home - target home.
/// Returns: messages for the user, or an error.
fn install_claude(home: &Path) -> Result<String, String> {
    eprintln!("home={}", home.display());
    let claude_dir = home.join(".claude");
    let program = claude_dir.join("claude-status-bar");
    let settings = claude_dir.join("settings.json");
    let segments = claude_dir.join("claude-status-bar.conf");
    let tools = std::env::current_exe().map_err(|err| err.to_string())?;
    install_program(&tools.with_file_name("claude-status-bar"), &program)?;
    remove_files(&claude_dir, &OLD_MODULES)?;
    write_segments(&segments, &fields_for("claude", &selection_path(home.to_str())))?;
    wire_settings(&settings, &program.display().to_string())?;
    let mut message = format!(
        "Installed status bar program to {}\nWired statusLine into {} (cca)\n",
        claude_dir.display(), settings.display()
    );
    // Claude Code hides the status line in projects it does not trust.
    let claude_json = home.join(".claude.json");
    if claude_json.exists() {
        trust_known(&claude_json)?;
        message += &format!("Ensured Claude workspace trust for known projects in {}\n", claude_json.display());
    }
    message += &format!("Enabled Claude Code status-bar segments at {}\n", segments.display());
    eprintln!("program={}", program.display());
    Ok(message)
}

/// Unwire and delete the renderer, keeping the user's segment list.
/// Parameters: home - target home.
/// Returns: a message for the user, or an error.
fn uninstall_claude(home: &Path) -> Result<String, String> {
    eprintln!("home={}", home.display());
    let claude_dir = home.join(".claude");
    // Unwire first so Claude Code never points at a deleted program.
    remove_settings(&claude_dir.join("settings.json"))?;
    remove_files(&claude_dir, &["claude-status-bar"])?;
    remove_files(&claude_dir, &OLD_MODULES)?;
    eprintln!("removed={}", claude_dir.display());
    Ok("Removed Claude Code status bar program and statusLine wiring\n".to_string())
}

/// Delete named files that may already be missing.
/// Parameters: dir - containing directory; names - file names.
/// Returns: None or the first deletion error.
fn remove_files(dir: &Path, names: &[&str]) -> Result<(), String> {
    eprintln!("dir={} names={names:?}", dir.display());
    for name in names {
        match fs::remove_file(dir.join(name)) {
            Err(err) if err.kind() != ErrorKind::NotFound => {
                return Err(format!("cannot remove {}: {err}", dir.join(name).display()));
            }
            _ => {}
        }
    }
    eprintln!("None");
    Ok(())
}

/// Describe an agent whose own CLI draws the display.
/// Parameters: name - display name; command - CLI command; installed - note shown
/// when the CLI exists; launcher - short launcher name.
/// Returns: a message stating whether the CLI is installed.
fn native_message(name: &str, command: &str, installed: &str, launcher: &str) -> String {
    eprintln!("name={name} command={command} launcher={launcher}");
    // A login shell sees the same PATH the user's launcher does.
    let found = Command::new("bash")
        .args(["-lc", "command -v \"$1\" >/dev/null", "bash", command])
        .stdin(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    let message = if found {
        format!("{name} rich TUI is provided natively by the installed {name} CLI ({installed})\n")
    } else {
        format!("{name} CLI is not installed; native rich TUI will be available after CLI installation ({launcher})\n")
    };
    eprintln!("{message:?}");
    message
}
