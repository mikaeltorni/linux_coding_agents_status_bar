//! Codex-style TOML and saved field selections handled by the public command.

mod common;

use common::{run, scratch};
use serde_json::{json, Value};
use std::fs;

const DEFAULTS: [&str; 7] = [
    "model-with-reasoning", "current-dir", "context-remaining", "branch-changes",
    "used-tokens", "total-input-tokens", "total-output-tokens",
];

/// A status line spread over several lines is one assignment.
/// Parameters: none.
/// Returns: None.
#[test]
fn multi_line_status_line_is_read_replaced_and_removed_whole() {
    println!("parameters=none");
    let home = scratch("multi");
    let file = home.join("config.toml");
    let path = file.to_str().unwrap();
    let text = "[tui]\nstatus_line = [\n  \"current-dir\", # keep [this]\n  \"used-tokens\",\n]\ntheme = \"x\"\n\n[other]\ny = 1\n";
    fs::write(&file, text).unwrap();
    assert_eq!(run(&["tui", "read", path]).1.trim(), r#"["current-dir", "used-tokens"]"#);
    assert_eq!(run(&["tui", "write", path, r#"["current-dir"]"#]).0, 0);
    assert_eq!(fs::read_to_string(&file).unwrap(),
        "[tui]\nstatus_line = [\"current-dir\"]\ntheme = \"x\"\n\n[other]\ny = 1\n");
    fs::write(&file, text).unwrap();
    assert_eq!(run(&["tui", "remove", path]).0, 0);
    assert_eq!(fs::read_to_string(&file).unwrap(), "[tui]\ntheme = \"x\"\n\n[other]\ny = 1\n");
    fs::remove_dir_all(home).unwrap();
    println!("None");
}

/// Single-line edits keep unrelated keys and drop only an empty table.
/// Parameters: none.
/// Returns: None.
#[test]
fn tui_edits_keep_unrelated_content() {
    println!("parameters=none");
    let home = scratch("tui");
    let file = home.join("config.toml");
    let path = file.to_str().unwrap();
    let head = "approval_policy = \"never\"\n";
    let wanted = r#"["current-dir","model-with-reasoning"]"#;
    let line = "status_line = [\"model-with-reasoning\",\"current-dir\"]\n";
    for (before, written, removed) in [
        (format!("{head}\n[tui]\nstatus_line = [\"old\"]\n"), format!("{head}\n[tui]\n{line}"), format!("{head}\n")),
        (head.to_string(), format!("{head}\n[tui]\n{line}"), format!("{head}\n")),
        (format!("[tui]\nnotifications = true\n\n[other]\nx = 1\n"),
         format!("[tui]\n{line}notifications = true\n\n[other]\nx = 1\n"),
         "[tui]\nnotifications = true\n\n[other]\nx = 1\n".to_string()),
    ] {
        fs::write(&file, &before).unwrap();
        assert_eq!(run(&["tui", "write", path, wanted]).0, 0);
        assert_eq!(fs::read_to_string(&file).unwrap(), written);
        assert_eq!(run(&["tui", "remove", path]).0, 0);
        assert_eq!(fs::read_to_string(&file).unwrap(), removed);
        assert_eq!(run(&["tui", "remove", path]).0, 0);
        assert_eq!(fs::read_to_string(&file).unwrap(), removed);
    }
    let missing = home.join("none.toml");
    assert_eq!(run(&["tui", "remove", missing.to_str().unwrap()]).0, 0);
    assert!(!missing.exists());
    fs::remove_dir_all(home).unwrap();
    println!("None");
}

/// Migration drops retired fields, keeps the worktree, and invents nothing.
/// Parameters: none.
/// Returns: None.
#[test]
fn migration_removes_only_retired_fields() {
    println!("parameters=none");
    let home = scratch("migrate");
    let file = home.join("fields.json");
    let path = file.to_str().unwrap();
    let legacy = json!(["model-with-reasoning", "current-dir", "git-branch", "context-remaining",
        "branch-changes", "used-tokens", "total-input-tokens", "total-output-tokens"]);
    for (before, after) in [
        (legacy, json!(DEFAULTS)),
        (json!(["model-with-reasoning", "current-dir", "project-name", "git-branch", "context-remaining"]),
         json!(["model-with-reasoning", "current-dir", "context-remaining"])),
        (json!(["model-with-reasoning", "branch-changes"]), json!(["model-with-reasoning", "branch-changes"])),
    ] {
        for agent in ["codex", "qwen", "openrouter", "nvidia"] {
            fs::write(&file, json!({agent: before}).to_string()).unwrap();
            assert_eq!(run(&["field", "migrate", path]).0, 0);
            let shown: Value = serde_json::from_str(&run(&["field", "get", agent, path]).1).unwrap();
            assert_eq!(shown, after, "{agent}");
        }
    }
    fs::remove_dir_all(home).unwrap();
    println!("None");
}

/// The TOML query used by Agent Command Center prints known fields in order.
/// Parameters: none.
/// Returns: None.
#[test]
fn toml_query_lists_defaults_without_a_selection_file() {
    println!("parameters=none");
    let home = scratch("toml");
    let expected = format!("[{}]", DEFAULTS.map(|id| format!("\"{id}\"")).join(","));
    for agent in ["codex", "qwen_tui", "openrouter", "nvidia"] {
        let (code, out, _) = run(&["field", "toml-array", agent, home.to_str().unwrap()]);
        assert_eq!((code, out.trim()), (0, expected.as_str()), "{agent}");
    }
    assert_eq!(run(&["field", "toml-array"]).0, 2);
    fs::remove_dir_all(home).unwrap();
    println!("None");
}

/// Aggregate previews show one labelled line per agent and no retired fields.
/// Parameters: none.
/// Returns: None.
#[test]
fn aggregate_preview_lists_every_agent() {
    println!("parameters=none");
    let home = scratch("aggregate");
    let (code, out, _) = run(&["preview", "aggregate", home.to_str().unwrap()]);
    assert_eq!(code, 0);
    let labels: Vec<_> = out.lines().filter_map(|line| line.split(']').next()).collect();
    assert_eq!(labels, ["[Codex", "[Qwen", "[OpenRouter", "[NVIDIA", "[Claude", "[Grok", "[Cline"]);
    assert!(out.lines().nth(1).unwrap().contains("ornstein"));
    assert!(out.contains("agent_command_center") && !out.contains("master"));
    fs::remove_dir_all(home).unwrap();
    println!("None");
}
