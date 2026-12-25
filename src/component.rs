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

/// List the Codex-style homes one agent owns.
/// Parameters: agent - normalized agent.
/// Returns: display name and home directories, or None for other agents.
fn codex_homes(agent: &str) -> Option<(&'static str, &'static [&'static str])> {
    match agent {
        "codex" => Some(("Codex", &[".codex", ".codex-api"])),
        "qwen" => Some(("Qwen (local Codex)", &[".codex-qwen"])),
        "openrouter" => Some(("OpenRouter (Codex)", &[".codex-openrouter"])),
        "nvidia" => Some(("NVIDIA (Codex)", &[".codex-nvidia"])),
        _ => None,
    }
}

/// Install one agent's status line.
/// Parameters: agent - normalized agent; home - target user's home.
/// Returns: a message for the user, or an error.
pub(crate) fn install_component(agent: &str, home: &Path) -> Result<String, String> {
    match (codex_homes(agent), agent) {
        (Some((name, dirs)), _) => install_codex(agent, name, dirs, home),
        (None, "claude") => install_claude(home),
        (None, "grok") => Ok(native_message("Grok", "grok")),
        _ => Ok(native_message("Cline", "cline")),
    }
}

/// Remove only what installing one agent added.
/// Parameters: agent - normalized agent; home - target user's home.
/// Returns: a message for the user, or an error; nothing installed is success.
pub(crate) fn uninstall_component(agent: &str, home: &Path) -> Result<String, String> {
    match (codex_homes(agent), agent) {
        (Some((name, dirs)), _) => uninstall_codex(name, dirs, home),
        (None, "claude") => uninstall_claude(home),
        _ => Ok(format!("The {agent} display belongs to its own CLI; this repository installed nothing to remove\n")),
    }
}

/// Write one agent's saved fields to its TOML files.
/// Parameters: agent - normalized agent; name - display name; dirs - owned
/// directories; home - target home.
/// Returns: a message for the user, or an error.
fn install_codex(agent: &str, name: &str, dirs: &[&str], home: &Path) -> Result<String, String> {
    let fields = prepare_fields(agent, home)?;
    for dir in dirs {
        write_tui(&home.join(dir).join("config.toml"), &fields)?;
    }
    Ok(format!("Configured the {name} status line in ~/{}\n", dirs.join(" and ~/")))
}

/// Create or repair the saved selections, then read one agent's fields.
/// Parameters: agent - normalized agent; home - target home.
/// Returns: selected fields or a write error.
fn prepare_fields(agent: &str, home: &Path) -> Result<Vec<String>, String> {
    let home = home.to_str();
    let path = selection_path(home);
    if path.exists() {
        migrate(&path)?;
    } else {
        init_fields(home)?;
    }
    Ok(fields_for(agent, &path))
}

/// Remove the status line from one agent's TOML files.
/// Parameters: name - display name; dirs - owned directories; home - target home.
/// Returns: a message for the user, or an error.
fn uninstall_codex(name: &str, dirs: &[&str], home: &Path) -> Result<String, String> {
    let mut removed = false;
    for dir in dirs {
        removed |= remove_tui(&home.join(dir).join("config.toml"))?;
    }
    let shown = dirs.join(" and ~/");
    Ok(if removed {
        format!("Removed the {name} status line from ~/{shown}\n")
    } else {
        format!("No {name} status line in ~/{shown}; nothing to remove\n")
    })
}

/// Install the renderer beside its segment list and wire it into Claude Code.
/// Parameters: home - target home.
/// Returns: a message for the user, or an error.
fn install_claude(home: &Path) -> Result<String, String> {
    let segments = prepare_fields("claude", home)?;
    let claude_dir = home.join(".claude");
    let program = claude_dir.join("claude-status-bar");
    let tools = std::env::current_exe().map_err(|err| err.to_string())?;
    install_program(&tools.with_file_name("claude-status-bar"), &program)?;
    write_segments(&claude_dir.join("claude-status-bar.conf"), &segments)?;
    wire_settings(&claude_dir.join("settings.json"), &program.display().to_string())?;
    remove_files(&claude_dir, &OLD_MODULES)?;
    // Claude Code hides the status line in projects it does not trust.
    let claude_json = home.join(".claude.json");
    if claude_json.exists() {
        trust_known(&claude_json)?;
    }
    Ok("Installed the Claude Code status line in ~/.claude and trusted its known projects\n".to_string())
}

/// Unwire and delete the renderer, keeping the user's segment list.
/// Parameters: home - target home.
/// Returns: a message for the user, or an error.
fn uninstall_claude(home: &Path) -> Result<String, String> {
    let claude_dir = home.join(".claude");
    // Unwire first so Claude Code never points at a deleted program.
    remove_settings(&claude_dir.join("settings.json"))?;
    remove_files(&claude_dir, &["claude-status-bar"])?;
    remove_files(&claude_dir, &OLD_MODULES)?;
    Ok("Removed the Claude Code status line from ~/.claude\n".to_string())
}

/// Delete named files that may already be missing.
/// Parameters: dir - containing directory; names - file names.
/// Returns: None or the first deletion error.
fn remove_files(dir: &Path, names: &[&str]) -> Result<(), String> {
    for name in names {
        match fs::remove_file(dir.join(name)) {
            Err(err) if err.kind() != ErrorKind::NotFound => {
                return Err(format!("cannot remove {}: {err}", dir.join(name).display()));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Describe an agent whose own CLI draws the display.
/// Parameters: name - display name; command - CLI command name.
/// Returns: a message stating whether the CLI is installed.
fn native_message(name: &str, command: &str) -> String {
    // A login shell sees the same PATH the user's launcher does.
    let found = Command::new("bash")
        .args(["-lc", "command -v \"$1\" >/dev/null", "bash", command])
        .stdin(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if found {
        format!("The installed {name} CLI provides its own status display\n")
    } else {
        format!("The {name} CLI is not installed; its status display comes with the CLI\n")
    }
}
