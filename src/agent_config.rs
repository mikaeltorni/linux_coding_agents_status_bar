//! Read and write the agent settings files that carry status-line fields.

use crate::tools::CODEX_FIELDS;
use crate::render::SEGMENT_IDS;
use serde_json::{json, Map, Value};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

fn normalize_codex(tokens: &[String]) -> Vec<String> {
    CODEX_FIELDS.iter().filter(|token| tokens.iter().any(|item| item == *token)).map(|token| (*token).to_string()).collect()
}

pub(crate) fn toml_array(tokens: &[String]) -> String {
    let inner = normalize_codex(tokens).iter().map(|token| format!("\"{token}\"")).collect::<Vec<_>>().join(",");
    format!("[{inner}]")
}

pub(crate) fn json_array(tokens: &[String]) -> String {
    format!("[{}]", tokens.iter().map(|token| format!("\"{token}\"")).collect::<Vec<_>>().join(", "))
}

pub(crate) fn json_strings(raw: &str) -> Result<Vec<String>, String> {
    let value: Value = serde_json::from_str(raw).map_err(|err| err.to_string())?;
    Ok(value.as_array().unwrap_or(&Vec::new()).iter().filter_map(Value::as_str).map(str::to_string).collect())
}

pub(crate) fn write_tui(path: &Path, tokens: &[String]) -> Result<(), String> {
    let status = format!("status_line = {}\n", toml_array(tokens));
    let mut lines: Vec<String> = if path.exists() {
        fs::read_to_string(path).map_err(|err| err.to_string())?.split_inclusive('\n').map(str::to_string).collect()
    } else {
        Vec::new()
    };
    let start = lines.iter().position(|line| line.trim() == "[tui]");
    let text = if let Some(start) = start {
        let end = lines.iter().skip(start + 1).position(|line| line.trim_start().starts_with('[')).map(|offset| start + 1 + offset).unwrap_or(lines.len());
        let item = lines.iter().enumerate().skip(start + 1).take(end.saturating_sub(start + 1)).find(|(_, line)| {
            line.split('#').next().unwrap_or("").split('=').next().unwrap_or("").trim() == "status_line"
        }).map(|(index, _)| index);
        if let Some(item) = item {
            lines[item] = status;
        } else {
            lines.insert(start + 1, status);
        }
        lines.concat()
    } else {
        let mut body = lines.concat();
        body = body.trim_end().to_string();
        if !body.is_empty() {
            body.push_str("\n\n");
        }
        format!("{body}[tui]\n{status}")
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    fs::write(path, text).map_err(|err| err.to_string())?;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    Ok(())
}

pub(crate) fn read_tui(path: &Path) -> Option<Vec<String>> {
    let text = fs::read_to_string(path).ok()?;
    let mut in_tui = false;
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line == "[tui]" {
            in_tui = true;
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_tui = false;
            continue;
        }
        if !in_tui {
            continue;
        }
        let (key, value) = line.split_once('=').unwrap_or((line, ""));
        if key.trim() != "status_line" {
            continue;
        }
        let value = value.trim();
        if !(value.starts_with('[') && value.ends_with(']')) {
            continue;
        }
        let body = value[1..value.len() - 1].trim();
        if body.is_empty() {
            return Some(Vec::new());
        }
        let parts = body
            .split(',')
            .map(|item| item.trim().trim_matches('"').trim_matches('\'').to_string())
            .filter(|item| CODEX_FIELDS.contains(&item.as_str()))
            .collect::<Vec<_>>();
        return Some(normalize_codex(&parts));
    }
    None
}

pub(crate) fn remove_tui(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let text = fs::read_to_string(path).map_err(|err| err.to_string())?;
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    let Some(start) = lines.iter().position(|line| line.trim() == "[tui]") else {
        return Ok(());
    };
    let end = lines.iter().skip(start + 1).position(|line| line.trim_start().starts_with('[')).map(|offset| start + 1 + offset).unwrap_or(lines.len());
    let Some(item) = lines.iter().enumerate().skip(start + 1).take(end.saturating_sub(start + 1)).find(|(_, line)| {
        line.split('#').next().unwrap_or("").split('=').next().unwrap_or("").trim() == "status_line"
    }).map(|(index, _)| index) else {
        return Ok(());
    };
    lines.remove(item);
    let end = end - 1;
    if !lines[start + 1..end.saturating_sub(0).min(lines.len())].iter().any(|line| line.trim().len() > 0 && start + 1 < end) {
        let drop_end = end.min(lines.len());
        if drop_end > start {
            lines.drain(start..drop_end.saturating_sub(if lines.get(item).is_some() { 0 } else { 0 }));
        }
    }
    // Recompute emptiness the way the Python writer does: after deletion, a
    // [tui] table with only blank lines is removed.
    let lines = simplify_empty_tui(lines);
    fs::write(path, lines.concat()).map_err(|err| err.to_string())?;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    Ok(())
}

fn simplify_empty_tui(mut lines: Vec<String>) -> Vec<String> {
    let Some(start) = lines.iter().position(|line| line.trim() == "[tui]") else {
        return lines;
    };
    let end = lines.iter().skip(start + 1).position(|line| line.trim_start().starts_with('[')).map(|offset| start + 1 + offset).unwrap_or(lines.len());
    if !lines[start + 1..end].iter().any(|line| !line.trim().is_empty()) {
        lines.drain(start..end);
    }
    lines
}

fn config_header() -> String {
    "# claude-status-bar.conf - status-bar segment selection.\n#\n# Generated by install.sh. One enabled segment id per line; '#' comments\n# and blank lines are ignored. Re-run the installer (optionally with\n# --select id,id,...) to change which segments appear.\n# Known ids, in bar order: model, project, context, five_hour, weekly, diff, tokens, cost.\n".to_string()
}

pub(crate) fn write_segments(path: &Path, ids: &[String]) -> Result<(), String> {
    let body: String = SEGMENT_IDS.iter().filter(|id| ids.iter().any(|item| item == *id)).map(|id| format!("{id}\n")).collect();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    fs::write(path, format!("{}{body}", config_header())).map_err(|err| err.to_string())
}

fn shell_quote(value: &str) -> String {
    if value.is_empty() {
        return "''".to_string();
    }
    if value.chars().all(|ch| ch.is_ascii_alphanumeric() || "@%+=:,./-_".contains(ch)) {
        return value.to_string();
    }
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

pub(crate) fn wire_settings(path: &Path, script: &str) -> Result<(), String> {
    let mut settings = read_object(path);
    settings.insert(
        "statusLine".to_string(),
        json!({"type": "command", "command": shell_quote(script), "refreshInterval": 5}),
    );
    write_pretty(path, &Value::Object(settings))
}

pub(crate) fn remove_settings(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let mut settings = read_object(path);
    if settings.remove("statusLine").is_none() {
        return Ok(());
    }
    write_pretty(path, &Value::Object(settings))
}

pub(crate) fn trust_project(path: &Path, project: &str) -> Result<(), String> {
    let key = Path::new(project).canonicalize().map_err(|err| err.to_string())?;
    let mut data = read_object(path);
    let projects = data.entry("projects".to_string()).or_insert_with(|| json!({}));
    if !projects.is_object() {
        *projects = json!({});
    }
    let projects = projects.as_object_mut().unwrap();
    let entry = projects.entry(key.display().to_string()).or_insert_with(|| json!({}));
    if !entry.is_object() {
        *entry = json!({});
    }
    if entry.get("hasTrustDialogAccepted").and_then(Value::as_bool) == Some(true) {
        return Ok(());
    }
    entry.as_object_mut().unwrap().insert("hasTrustDialogAccepted".to_string(), Value::Bool(true));
    write_compact(path, &Value::Object(data))
}

pub(crate) fn trust_known(path: &Path) -> Result<(), String> {
    let data = read_object(path);
    let Some(projects) = data.get("projects").and_then(Value::as_object).cloned() else {
        return Ok(());
    };
    for (raw, _) in projects {
        let project = PathBuf::from(&raw);
        if project.is_dir() {
            trust_project(path, &raw)?;
        }
    }
    Ok(())
}

fn read_object(path: &Path) -> Map<String, Value> {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| match value {
            Value::Object(map) => Some(map),
            _ => None,
        })
        .unwrap_or_default()
}

fn write_pretty(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|err| err.to_string())?;
    fs::write(path, format!("{text}\n")).map_err(|err| err.to_string())
}

fn write_compact(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let text = serde_json::to_string(value).map_err(|err| err.to_string())?;
    fs::write(path, format!("{text}\n")).map_err(|err| err.to_string())
}
