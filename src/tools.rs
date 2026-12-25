//! Status-bar tool commands: argument parsing and dispatch.
//!
//! Argument parsing lives in `parse`. Each command's result lives in its own
//! function. `run` only dispatches.

use crate::trace::{exit, trace};
use crate::catalog::{codex_defaults, find_agent};
use crate::claude_settings::{remove_settings, trust_known, trust_project, wire_settings, write_segments};
use crate::component::{install_component, uninstall_component};
use crate::field_menu::configure_fields;
use crate::preview::{preview_aggregate, preview_component};
use crate::selections::{fields_for, init_fields, migrate, selection_path};
use crate::tui_config::{json_array, json_strings, read_tui, remove_tui, toml_array, write_tui};
use std::path::{Path, PathBuf};

/// Run one status-bar tool command.
///
/// Parameters: args - arguments after the program name.
///
/// Returns: the process exit code.
pub fn run(args: Vec<String>) -> i32 {
    trace!("args={args:?}");
    let result = match parse(&args) {
        Ok(command) => execute(command),
        Err(message) => {
            eprintln!("{message}");
            2
        }
    };
    exit(result)
}

/// One fully parsed tool operation.
#[derive(Debug)]
enum Command {
    ComponentInstall { agent: &'static str, home: String },
    ComponentUninstall { agent: &'static str, home: String },
    FieldPath { home: Option<String> },
    FieldInit { home: Option<String> },
    FieldGet { agent: String, path: Option<String> },
    FieldMigrate { path: Option<String> },
    FieldConfigure { agent: String, home: Option<String> },
    FieldToml { agent: String, home: Option<String> },
    PreviewComponent { id: String, home: Option<String> },
    PreviewAggregate { home: Option<String> },
    TuiWrite { config: String, tokens: Vec<String> },
    TuiRead { config: String },
    TuiRemove { config: String },
    Segment { config: String, ids: Vec<String> },
    ConfigInit { path: String },
    SettingsWire { settings: String, script: String },
    SettingsRemove { settings: String },
    SettingsTrust { claude_json: String, project: String },
    SettingsKnown { claude_json: String },
}

/// Parse the command group and delegate its operands.
/// Parameters: args - arguments after the program name.
/// Returns: the parsed operation or a usage error.
fn parse(args: &[String]) -> Result<Command, String> {
    trace!("args={args:?}");
    let group = args.first().ok_or_else(|| "usage: status-bar-tools COMMAND".to_string())?;
    let rest = &args[1..];
    let result = match group.as_str() {
        "component" => parse_component(rest),
        "field" => parse_field(rest),
        "preview" => parse_preview(rest),
        "tui" => parse_tui(rest),
        "segment" => {
            if rest.len() < 2 {
                return exit(Err("usage: status-bar-tools segment CONFIG JSON".into()));
            }
            Ok(Command::Segment { config: rest[0].clone(), ids: json_strings(&rest[1])? })
        }
        "config" => {
            if rest.first().map(String::as_str) != Some("init") || rest.len() < 2 {
                return exit(Err("usage: status-bar-tools config init PATH".into()));
            }
            Ok(Command::ConfigInit { path: rest[1].clone() })
        }
        "settings" => parse_settings(rest),
        other => Err(format!("unknown command: {other}")),
    };
    exit(result)
}

/// Parse all field commands before dispatch, including complete configure arity.
/// Parameters: args - raw field subcommand tokens.
/// Returns: parsed field operation or usage error.
fn parse_field(args: &[String]) -> Result<Command, String> {
    trace!("args={args:?}");
    let command = args.first().ok_or_else(|| "usage: status-bar-tools field COMMAND".to_string())?;
    let result = match command.as_str() {
        "path" => Ok(Command::FieldPath { home: path_arg(args) }),
        "init" => Ok(Command::FieldInit { home: args.get(1).cloned() }),
        "migrate" => Ok(Command::FieldMigrate { path: args.get(1).cloned() }),
        "configure" if (2..=3).contains(&args.len()) => Ok(Command::FieldConfigure {
            agent: field_agent(args)?, home: args.get(2).cloned(),
        }),
        "configure" => Err("usage: status-bar-tools field configure AGENT [HOME]".into()),
        "get" => Ok(Command::FieldGet {
            agent: field_agent(args)?,
            path: path_arg(args),
        }),
        "toml-array" => Ok(Command::FieldToml {
            agent: field_agent(args)?,
            home: args.get(2).cloned(),
        }),
        other => Err(format!("unknown field command: {other}")),
    };
    exit(result)
}

/// Parse a component install or uninstall command.
/// Parameters: args - tokens after `component`.
/// Returns: the parsed operation or a usage error.
fn parse_component(args: &[String]) -> Result<Command, String> {
    trace!("args={args:?}");
    let usage = "usage: status-bar-tools component {install|uninstall} ID HOME";
    if args.len() != 3 {
        return exit(Err(usage.into()));
    }
    let (agent, home) = (agent_arg(args)?, args[2].clone());
    let result = match args[0].as_str() {
        "install" => Ok(Command::ComponentInstall { agent, home }),
        "uninstall" => Ok(Command::ComponentUninstall { agent, home }),
        _ => Err(usage.into()),
    };
    exit(result)
}

/// Read a field command's agent; unsupported names pass through unchanged.
/// Parameters: args - subcommand tokens with the agent in second position.
/// Returns: the canonical or given name, or an error when it is missing.
fn field_agent(args: &[String]) -> Result<String, String> {
    trace!("args={args:?}");
    let id = args.get(1).ok_or_else(|| format!("field {} needs an agent", args[0]))?;
    exit(Ok(find_agent(id).unwrap_or(id).to_string()))
}

/// Read the agent operand that follows a subcommand.
/// Parameters: args - subcommand tokens with the agent in second position.
/// Returns: the supported agent or an error naming the bad value.
fn agent_arg(args: &[String]) -> Result<&'static str, String> {
    trace!("args={args:?}");
    let id = args.get(1).ok_or_else(|| format!("{} needs an agent", args[0]))?;
    exit(find_agent(id).ok_or_else(|| format!("unknown agent: {id}")))
}

/// Read an optional trailing path operand.
/// Parameters: args - subcommand tokens.
/// Returns: the last operand when it looks like a path.
fn path_arg(args: &[String]) -> Option<String> {
    trace!("args={args:?}");
    exit(args[1..].last().filter(|value| value.starts_with(['/', '.'])).cloned())
}

/// Parse a preview command.
/// Parameters: args - tokens after `preview`.
/// Returns: the parsed operation or a usage error.
fn parse_preview(args: &[String]) -> Result<Command, String> {
    trace!("args={args:?}");
    let result = match args.first().map(String::as_str) {
        Some("component") => Ok(Command::PreviewComponent {
            id: args.get(1).cloned().unwrap_or_default(),
            home: args.get(2).cloned(),
        }),
        Some("aggregate") => Ok(Command::PreviewAggregate { home: args.get(1).cloned() }),
        _ => Err("usage: status-bar-tools preview {component|aggregate}".into()),
    };
    exit(result)
}

/// Parse a Codex-style TOML command.
/// Parameters: args - tokens after `tui`.
/// Returns: the parsed operation or a usage error.
fn parse_tui(args: &[String]) -> Result<Command, String> {
    trace!("args={args:?}");
    let command = args.first().ok_or_else(|| "usage: status-bar-tools tui {write|read|remove}".to_string())?;
    let config = args.get(1).cloned().ok_or_else(|| "tui needs a config path".to_string())?;
    let result = match command.as_str() {
        "write" => {
            let tokens = if args.len() > 2 {
                if args[2].starts_with('[') {
                    json_strings(&args[2])?
                } else {
                    args[2..].to_vec()
                }
            } else {
                codex_defaults()
            };
            Ok(Command::TuiWrite { config, tokens })
        }
        "read" => Ok(Command::TuiRead { config }),
        "remove" => Ok(Command::TuiRemove { config }),
        other => Err(format!("unknown tui command: {other}")),
    };
    exit(result)
}

/// Parse a Claude settings command.
/// Parameters: args - tokens after `settings`.
/// Returns: the parsed operation or a usage error.
fn parse_settings(args: &[String]) -> Result<Command, String> {
    trace!("args={args:?}");
    let result = match args.first().map(String::as_str) {
        Some("--remove") if args.len() == 2 => Ok(Command::SettingsRemove { settings: args[1].clone() }),
        Some("--ensure-trust") if args.len() == 3 => Ok(Command::SettingsTrust {
            claude_json: args[1].clone(),
            project: args[2].clone(),
        }),
        Some("--ensure-known-trust") if args.len() == 2 => Ok(Command::SettingsKnown { claude_json: args[1].clone() }),
        Some(_) if args.len() == 2 => Ok(Command::SettingsWire { settings: args[0].clone(), script: args[1].clone() }),
        _ => Err("usage: status-bar-tools settings SETTINGS SCRIPT".into()),
    };
    exit(result)
}

/// Dispatch parsed operations and report their output or failure status.
/// Parameters: command - fully parsed tool operation.
/// Returns: process exit status, including silent checklist cancellation.
fn execute(command: Command) -> i32 {
    trace!("command={command:?}");
    let result = match command {
        Command::FieldPath { home } => Ok(format!("{}\n", selection_path(home.as_deref()).display())),
        Command::FieldInit { home } => init_fields(home.as_deref()).map(|_| String::new()),
        Command::ComponentInstall { agent, home } => install_component(agent, Path::new(&home)),
        Command::ComponentUninstall { agent, home } => uninstall_component(agent, Path::new(&home)),
        Command::FieldGet { agent, path } => Ok(format!("{}\n", json_array(&fields_for(&agent, &selection_operand(path))))),
        Command::FieldMigrate { path } => migrate(&selection_operand(path)).map(|_| String::new()),
        Command::FieldConfigure { agent, home } => return exit(match configure_fields(&agent, home.as_deref()) {
            Ok(code) => code,
            Err(message) => { eprintln!("{message}"); 1 },
        }),
        Command::FieldToml { agent, home } => Ok(format!("{}\n", toml_array(&fields_for(&agent, &selection_path(home.as_deref()))))),
        Command::PreviewComponent { id, home } => Ok(format!("{}\n", preview_component(&id, home.as_deref()))),
        Command::PreviewAggregate { home } => Ok(format!("{}\n", preview_aggregate(home.as_deref()))),
        Command::TuiWrite { config, tokens } => write_tui(Path::new(&config), &tokens).map(|_| String::new()),
        Command::TuiRead { config } => Ok(format!("{}\n", json_array(&read_tui(Path::new(&config)).unwrap_or_default()))),
        Command::TuiRemove { config } => remove_tui(Path::new(&config)).map(|_| String::new()),
        Command::Segment { config, ids } => write_segments(Path::new(&config), &ids).map(|_| String::new()),
        Command::ConfigInit { path } => write_segments(Path::new(&path), &[]).map(|_| String::new()),
        Command::SettingsWire { settings, script } => wire_settings(Path::new(&settings), &script).map(|_| String::new()),
        Command::SettingsRemove { settings } => remove_settings(Path::new(&settings)).map(|_| String::new()),
        Command::SettingsTrust { claude_json, project } => trust_project(Path::new(&claude_json), &project).map(|_| String::new()),
        Command::SettingsKnown { claude_json } => trust_known(Path::new(&claude_json)).map(|_| String::new()),
    };
    let result = match result {
        Ok(text) => {
            print!("{text}");
            0
        }
        Err(message) => {
            eprintln!("{message}");
            1
        }
    };
    exit(result)
}

/// Resolve an optional selection-file operand.
/// Parameters: path - explicit file, when given.
/// Returns: that file or the target user's standard selection file.
fn selection_operand(path: Option<String>) -> PathBuf {
    trace!("path={path:?}");
    exit(path.map(PathBuf::from).unwrap_or_else(|| selection_path(None)))
}
