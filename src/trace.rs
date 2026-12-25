//! Entry and exit prints on stderr, with one switch for commands that must be silent.

use std::fmt::Debug;
use std::sync::atomic::{AtomicBool, Ordering};

static SILENT: AtomicBool = AtomicBool::new(false);

/// Turn off entry and exit prints for a command that must stay silent.
/// It prints nothing itself, because its callers require silence from the start.
/// Parameters: none.
/// Returns: None.
pub fn silence() {
    SILENT.store(true, Ordering::Relaxed);
}

/// Tell whether prints are on; printing here would repeat for every print.
/// Parameters: none.
/// Returns: true unless this process was silenced.
pub(crate) fn enabled() -> bool {
    !SILENT.load(Ordering::Relaxed)
}

/// Print one line to stderr; a closed stderr is ignored and a silent command formats nothing.
macro_rules! trace {
    ($($part:tt)*) => {
        if crate::trace::enabled() {
            use std::io::Write as _;
            let _ = writeln!(std::io::stderr(), $($part)*);
        }
    };
}
pub(crate) use trace;

/// Print an entry line for a program outside this library.
/// Parameters: text - safe description of the parameters.
/// Returns: None.
pub fn entry(text: &str) {
    trace!("{text}");
}

/// Print a function's complete result and pass it through.
/// Parameters: result - ordinary value without private content.
/// Returns: the same value.
pub fn exit<T: Debug>(result: T) -> T {
    trace!("{result:?}");
    result
}

/// Print a safe label for a private result and pass it through.
/// Parameters: label - text that replaces the value; result - private value.
/// Returns: the same value.
pub(crate) fn exit_private<T>(label: &str, result: T) -> T {
    trace!("result=<redacted {label}>");
    result
}
