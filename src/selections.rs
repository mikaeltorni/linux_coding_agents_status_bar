//! Saved per-agent field selections.

use crate::trace::{exit, trace};
use crate::catalog::{codex_defaults, defaults_for, AGENTS, CODEX_STYLE, LEGACY_CODEX, REMOVED};
use crate::files::write_text;
use serde_json::{json, Map, Value};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Locate the selection file.
/// Parameters: home - explicit home; otherwise `TARGET_HOME`, then `HOME`.
/// Returns: the selection file path inside that home.
pub(crate) fn selection_path(home: Option<&str>) -> PathBuf {
    trace!("home={home:?}");
    let from_env = |name: &str| env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    let home = home
        .map(PathBuf::from)
        .or_else(|| from_env("TARGET_HOME"))
        .or_else(|| from_env("HOME"))
        .unwrap_or_else(|| PathBuf::from("/"));
    exit(home.join(".config/claude_code_status_bar/field-selections.json"))
}

/// Build the selections used before the user changes anything.
/// Parameters: none.
/// Returns: every agent mapped to its default fields.
fn empty_document() -> Map<String, Value> {
    trace!("parameters=none");
    exit(AGENTS.iter().map(|agent| ((*agent).to_string(), json!(defaults_for(agent)))).collect())
}

/// Load saved selections over the defaults.
/// Parameters: path - selection file; missing or malformed files use defaults.
/// Returns: every agent mapped to its selected fields.
pub(crate) fn load_document(path: &Path) -> Map<String, Value> {
    trace!("path={path:?}");
    let mut doc = empty_document();
    let Ok(text) = fs::read_to_string(path) else {
        return exit(doc);
    };
    let Ok(Value::Object(raw)) = serde_json::from_str::<Value>(&text) else {
        return exit(doc);
    };
    for agent in AGENTS {
        if let Some(Value::Array(values)) = raw.get(agent) {
            let fields: Vec<&str> = values.iter().filter_map(Value::as_str).collect();
            doc.insert(agent.to_string(), json!(fields));
        }
    }
    exit(doc)
}

/// Save selections readable only by their owner.
/// Parameters: doc - complete selections; path - destination file.
/// Returns: None or a write error.
pub(crate) fn save_document(doc: &Map<String, Value>, path: &Path) -> Result<(), String> {
    trace!("doc={doc:?} path={path:?}");
    let text = serde_json::to_string_pretty(doc).map_err(|err| err.to_string())?;
    exit(write_text(path, &format!("{text}\n"), Some(0o600)))
}

/// Replace the selection file with defaults.
/// Parameters: home - optional target home.
/// Returns: None or a write error.
pub(crate) fn init_fields(home: Option<&str>) -> Result<(), String> {
    trace!("home={home:?}");
    exit(save_document(&empty_document(), &selection_path(home)))
}

/// Read one agent's selected fields.
/// Parameters: agent - normalized agent; path - selection file.
/// Returns: saved fields, or defaults when none are saved.
pub(crate) fn fields_for(agent: &str, path: &Path) -> Vec<String> {
    trace!("agent={agent:?} path={path:?}");
    let result = load_document(path)
        .get(agent)
        .and_then(Value::as_array)
        .map(|values| values.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    exit(result)
}

/// Drop retired project and Git-branch tokens from saved Codex-style selections.
/// Parameters: path - selection file; a missing file is left missing.
/// Returns: None or a write error; an up-to-date file is not rewritten.
pub(crate) fn migrate(path: &Path) -> Result<(), String> {
    trace!("path={path:?}");
    if !path.exists() {
        return exit(Ok(()));
    }
    let mut doc = load_document(path);
    let mut changed = false;
    for agent in CODEX_STYLE {
        let current = fields_for(agent, path);
        // The untouched old default becomes the new default.
        let next: Vec<String> = if current == LEGACY_CODEX {
            codex_defaults()
        } else {
            current.iter().filter(|token| !REMOVED.contains(&token.as_str())).cloned().collect()
        };
        if next != current {
            doc.insert(agent.to_string(), json!(next));
            changed = true;
        }
    }
    if changed {
        save_document(&doc, path)?;
    }
    exit(Ok(()))
}
