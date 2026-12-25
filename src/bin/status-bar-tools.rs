//! Field selection, preview, and config-write commands for the status bar.

use claude_status_bar::trace::{entry, exit, silence};

/// Run one command. The field checklist stays silent: stderr would draw over its
/// terminal screen, and its non-terminal form is specified to print nothing.
/// Parameters: none.
/// Returns: None; the process exits with the command's status.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.starts_with(&["field".to_string(), "configure".to_string()]) {
        silence();
    }
    entry("parameters=none");
    let code = claude_status_bar::tools::run(args);
    std::process::exit(exit(code));
}
