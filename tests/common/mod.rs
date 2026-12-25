//! Shared helpers for tests of the public `status-bar-tools` command.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Create an empty private home for one test.
/// Parameters: name - unique test label.
/// Returns: the directory path.
pub fn scratch(name: &str) -> PathBuf {
    println!("name={name}");
    let home = std::env::temp_dir().join(format!("status-bar-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    println!("{}", home.display());
    home
}

/// Run the built command.
/// Parameters: args - arguments after the program name.
/// Returns: exit code, stdout and stderr.
pub fn run(args: &[&str]) -> (i32, String, String) {
    println!("args={args:?}");
    let output = Command::new(env!("CARGO_BIN_EXE_status-bar-tools")).args(args).output().unwrap();
    let result = (
        output.status.code().unwrap_or(1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    );
    println!("{result:?}");
    result
}
