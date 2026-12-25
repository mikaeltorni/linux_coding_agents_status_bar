//! Entry and exit prints of the public programs.

mod common;

use common::{run, scratch};
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

/// The renderer prints one stdout line and nothing on stderr.
/// Parameters: none.
/// Returns: None.
#[test]
fn renderer_keeps_stderr_empty() {
    println!("parameters=none");
    let home = scratch("trace-render");
    let mut child = Command::new(env!("CARGO_BIN_EXE_claude-status-bar"))
        .env("CAS_STATE_DIR", &home)
        .env("CAS_SEGMENTS", "model")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(br#"{"model":{"display_name":"Opus"}}"#).unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stdout), "Opus\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    fs::remove_dir_all(home).unwrap();
    println!("None");
}

/// Tool prints go to stderr, stdout stays exact, and file content is never shown.
/// Parameters: none.
/// Returns: None.
#[test]
fn tools_trace_without_private_settings() {
    println!("parameters=none");
    let home = scratch("trace-tools");
    let settings = home.join("settings.json");
    fs::write(&settings, r#"{"env":{"API_KEY":"private-value"}}"#).unwrap();
    let (code, out, err) = run(&["settings", settings.to_str().unwrap(), "/bin/bar"]);
    assert_eq!((code, out.as_str()), (0, ""));
    assert!(err.contains("value=<redacted settings>") && err.contains("Ok(())"), "{err}");
    assert!(!err.contains("private-value"), "{err}");

    let config = home.join("config.toml");
    fs::write(&config, "token = \"private-value\"\n[tui]\nstatus_line = [\"current-dir\"]\n").unwrap();
    let (code, out, err) = run(&["tui", "read", config.to_str().unwrap()]);
    assert_eq!((code, out.trim()), (0, r#"["current-dir"]"#));
    assert!(err.contains("result=<redacted config lines>"), "{err}");
    assert!(!err.contains("private-value"), "{err}");

    let (code, _, err) = run(&["field", "configure", "claude", home.to_str().unwrap()]);
    assert_eq!((code, err.as_str()), (0, ""));
    fs::remove_dir_all(home).unwrap();
    println!("None");
}
