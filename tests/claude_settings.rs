//! Claude settings, trust and segment files written by the public command.

mod common;

use common::{run, scratch};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// Read one JSON file.
/// Parameters: path - file to read.
/// Returns: the parsed value.
fn load(path: &Path) -> Value {
    println!("path={}", path.display());
    let value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    println!("{value}");
    value
}

/// Unreadable settings must never be replaced by an almost empty file.
/// Parameters: none.
/// Returns: None.
#[test]
fn malformed_settings_are_reported_and_left_unchanged() {
    println!("parameters=none");
    let home = scratch("malformed");
    let file = home.join("settings.json");
    let path = file.to_str().unwrap();
    for text in ["{\"theme\": \"dark\",", "[1]"] {
        for args in [
            vec!["settings", path, "/bin/bar"],
            vec!["settings", "--remove", path],
            vec!["settings", "--ensure-trust", path, home.to_str().unwrap()],
            vec!["settings", "--ensure-known-trust", path],
        ] {
            fs::write(&file, text).unwrap();
            let (code, out, err) = run(&args);
            assert_eq!((code, out.as_str()), (1, ""), "{args:?}");
            assert!(err.contains("not a JSON object"), "{args:?}: {err}");
            assert_eq!(fs::read_to_string(&file).unwrap(), text, "{args:?}");
        }
    }
    fs::remove_dir_all(home).unwrap();
    println!("None");
}

/// Costs and other decimals keep their exact value when the file is rewritten.
/// Parameters: none.
/// Returns: None.
#[test]
fn decimal_values_survive_a_rewrite() {
    println!("parameters=none");
    let home = scratch("decimal");
    let file = home.join(".claude.json");
    let project = home.to_str().unwrap();
    let costs = "70.81442692123035,30.94981026921474,118.81747278320431,46.49168124072308,19.954528703876974,120.47730434552246,275.3865129263157,240.13570544874256,229.54878075163154,66.5784527070953,161.00400245244407,83.00479303243506";
    fs::write(&file, format!("{{\"costs\":[{costs}],\"projects\":{{\"{project}\":{{}}}}}}")).unwrap();
    assert_eq!(run(&["settings", "--ensure-known-trust", file.to_str().unwrap()]).0, 0);
    assert!(fs::read_to_string(&file).unwrap().contains(costs));
    fs::remove_dir_all(home).unwrap();
    println!("None");
}

/// Wiring quotes the command, keeps other settings, and is fully removable.
/// Parameters: none.
/// Returns: None.
#[test]
fn wiring_preserves_other_settings_and_quotes_spaces() {
    println!("parameters=none");
    let home = scratch("wire");
    let file = home.join("Claude Config/settings.json");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "{\"theme\": \"dark\"}").unwrap();
    let path = file.to_str().unwrap();
    assert_eq!(run(&["settings", path, "/a b/claude-status-bar"]).0, 0);
    let wired = json!({"theme": "dark", "statusLine": {
        "type": "command", "command": "'/a b/claude-status-bar'", "refreshInterval": 5}});
    assert_eq!(load(&file), wired);
    assert_eq!(run(&["settings", "--remove", path]).0, 0);
    assert_eq!(load(&file), json!({"theme": "dark"}));
    let missing = home.join("none.json");
    assert_eq!(run(&["settings", "--remove", missing.to_str().unwrap()]).0, 0);
    assert!(!missing.exists());
    fs::remove_dir_all(home).unwrap();
    println!("None");
}

/// Explicit trust creates the entry, keeps its other keys, and is idempotent.
/// Parameters: none.
/// Returns: None.
#[test]
fn explicit_trust_keeps_other_project_keys() {
    println!("parameters=none");
    let home = scratch("trust");
    let project = home.join("repo");
    fs::create_dir_all(&project).unwrap();
    let project = project.canonicalize().unwrap();
    let key = project.to_str().unwrap();
    let file = home.join(".claude.json");
    let args = ["settings", "--ensure-trust", file.to_str().unwrap(), key];
    fs::write(&file, json!({"projects": {key: {"allowedTools": [], "hasTrustDialogAccepted": false}}}).to_string()).unwrap();
    for _ in 0..2 {
        assert_eq!(run(&args).0, 0);
        assert_eq!(load(&file)["projects"][key], json!({"allowedTools": [], "hasTrustDialogAccepted": true}));
    }
    fs::remove_file(&file).unwrap();
    assert_eq!(run(&args).0, 0);
    assert_eq!(load(&file)["projects"][key]["hasTrustDialogAccepted"], json!(true));
    fs::remove_dir_all(home).unwrap();
    println!("None");
}

/// Known-project trust skips recorded folders that no longer exist.
/// Parameters: none.
/// Returns: None.
#[test]
fn known_trust_updates_only_existing_projects() {
    println!("parameters=none");
    let home = scratch("known").canonicalize().unwrap();
    let file = home.join(".claude.json");
    let (present, missing) = (home.to_str().unwrap(), "/nonexistent/status-bar-project");
    fs::write(&file, json!({"projects": {
        present: {"hasTrustDialogAccepted": false}, missing: {"hasTrustDialogAccepted": false}}}).to_string()).unwrap();
    assert_eq!(run(&["settings", "--ensure-known-trust", file.to_str().unwrap()]).0, 0);
    let projects = &load(&file)["projects"];
    assert_eq!(projects[present]["hasTrustDialogAccepted"], json!(true));
    assert_eq!(projects[missing]["hasTrustDialogAccepted"], json!(false));
    fs::remove_dir_all(home).unwrap();
    println!("None");
}

/// Segment files use canonical order and drop unknown names.
/// Parameters: none.
/// Returns: None.
#[test]
fn segment_file_is_canonical_and_replaceable() {
    println!("parameters=none");
    let home = scratch("segments");
    let file = home.join("bar.conf");
    let path = file.to_str().unwrap();
    for (ids, expected) in [
        (r#"["cost","context","bogus","model"]"#, vec!["model", "context", "cost"]),
        (r#"["weekly"]"#, vec!["weekly"]),
        ("[]", vec![]),
    ] {
        assert_eq!(run(&["segment", path, ids]).0, 0);
        let text = fs::read_to_string(&file).unwrap();
        let listed: Vec<_> = text.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).collect();
        assert_eq!(listed, expected, "{ids}");
    }
    fs::remove_dir_all(home).unwrap();
    println!("None");
}
