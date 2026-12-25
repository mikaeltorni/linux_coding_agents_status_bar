//! Edit the `[tui] status_line` key of Codex-style TOML files.

use crate::trace::{exit, exit_private, trace};
use crate::catalog::CODEX_FIELDS;
use crate::files::write_text;
use std::fs;
use std::ops::Range;
use std::path::Path;

/// Position of the `[tui]` table inside a file split into lines.
#[derive(Debug)]
struct TuiTable {
    header: usize,
    end: usize,
    status: Option<Range<usize>>,
}

/// Keep known tokens once, in canonical order.
/// Parameters: tokens - requested tokens.
/// Returns: supported tokens.
fn normalize_codex(tokens: &[String]) -> Vec<String> {
    trace!("tokens={tokens:?}");
    exit(CODEX_FIELDS.iter().filter(|token| tokens.iter().any(|item| item == *token)).map(|token| (*token).to_string()).collect())
}

/// Format supported tokens as a TOML array.
/// Parameters: tokens - requested tokens.
/// Returns: the array text.
pub(crate) fn toml_array(tokens: &[String]) -> String {
    trace!("tokens={tokens:?}");
    let inner = normalize_codex(tokens).iter().map(|token| format!("\"{token}\"")).collect::<Vec<_>>().join(",");
    exit(format!("[{inner}]"))
}

/// Format identifiers as a one-line JSON array.
/// Parameters: tokens - identifiers to print.
/// Returns: the array text with a space after each comma.
pub(crate) fn json_array(tokens: &[String]) -> String {
    trace!("tokens={tokens:?}");
    let items = tokens.iter().map(|token| serde_json::Value::from(token.as_str()).to_string());
    exit(format!("[{}]", items.collect::<Vec<_>>().join(", ")))
}

/// Parse a JSON array of strings.
/// Parameters: raw - JSON text.
/// Returns: the strings or a parse error.
pub(crate) fn json_strings(raw: &str) -> Result<Vec<String>, String> {
    trace!("raw={raw:?}");
    exit(serde_json::from_str(raw).map_err(|err| format!("expected a JSON array of strings: {err}")))
}

/// Remove a trailing comment and surrounding space from a header or key line.
/// Parameters: line - raw TOML line.
/// Returns: the remaining text.
fn code(line: &str) -> &str {
    trace!("line=<redacted config line>");
    exit_private("config line", line.split('#').next().unwrap_or("").trim())
}

/// Count the lines used by one assignment, including a multi-line array.
/// Parameters: lines - file lines from the assignment onward.
/// Returns: the line count; an unclosed array counts as one line.
fn assignment_lines(lines: &[String]) -> usize {
    trace!("lines=<redacted config lines>");
    let mut depth = 0_i32;
    for (index, line) in lines.iter().enumerate() {
        let mut quote = None;
        let mut escaped = false;
        for ch in line.chars() {
            match quote {
                Some(open) => {
                    if ch == open && !escaped {
                        quote = None;
                    }
                    escaped = ch == '\\' && open == '"' && !escaped;
                }
                None => match ch {
                    '"' | '\'' => quote = Some(ch),
                    '#' => break,
                    '[' => depth += 1,
                    ']' => depth -= 1,
                    _ => {}
                },
            }
        }
        if depth <= 0 {
            return exit(index + 1);
        }
    }
    exit(1)
}

/// Find the `[tui]` table and its `status_line` assignment.
/// Parameters: lines - complete file lines.
/// Returns: the table position, or None when the file has no such table.
fn locate(lines: &[String]) -> Option<TuiTable> {
    trace!("lines=<redacted config lines>");
    let header = lines.iter().position(|line| code(line) == "[tui]")?;
    let mut table = TuiTable { header, end: header + 1, status: None };
    while table.end < lines.len() && !lines[table.end].trim_start().starts_with('[') {
        let next = table.end + assignment_lines(&lines[table.end..]);
        let key = code(&lines[table.end]).split('=').next().unwrap_or("").trim();
        if key == "status_line" && table.status.is_none() {
            table.status = Some(table.end..next);
        }
        table.end = next;
    }
    exit(Some(table))
}

/// Read a file as lines that keep their endings.
/// Parameters: path - file to read; a missing file is empty.
/// Returns: the lines or a read error.
fn read_lines(path: &Path) -> Result<Vec<String>, String> {
    trace!("path={path:?}");
    if !path.exists() {
        return exit_private("config lines", Ok(Vec::new()));
    }
    let text = fs::read_to_string(path).map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    exit_private("config lines", Ok(text.split_inclusive('\n').map(str::to_string).collect()))
}

/// Set `status_line` and keep every other line.
/// Parameters: path - TOML file, created when missing; tokens - fields to show.
/// Returns: None or a read or write error.
pub(crate) fn write_tui(path: &Path, tokens: &[String]) -> Result<(), String> {
    trace!("path={path:?} tokens={tokens:?}");
    let status = format!("status_line = {}\n", toml_array(tokens));
    let mut lines = read_lines(path)?;
    let text = match locate(&lines) {
        Some(table) => {
            let at = table.status.unwrap_or(table.header + 1..table.header + 1);
            if !lines[table.header].ends_with('\n') {
                lines[table.header].push('\n');
            }
            lines.splice(at, [status]);
            lines.concat()
        }
        None => {
            let body = lines.concat();
            let body = body.trim_end();
            let gap = if body.is_empty() { "" } else { "\n\n" };
            format!("{body}{gap}[tui]\n{status}")
        }
    };
    exit(write_text(path, &text, Some(0o600)))
}

/// Read the enabled status-line tokens.
/// Parameters: path - TOML file.
/// Returns: supported tokens, or None without a readable array assignment.
pub(crate) fn read_tui(path: &Path) -> Option<Vec<String>> {
    trace!("path={path:?}");
    let lines = read_lines(path).ok()?;
    let status = locate(&lines)?.status?;
    let text: String = lines[status].iter().map(|line| code(line)).collect();
    let body = text.split_once('=')?.1.trim().strip_prefix('[')?.strip_suffix(']')?.to_string();
    let tokens: Vec<String> = body.split(',').map(|item| item.trim().trim_matches(['"', '\'']).to_string()).collect();
    exit(Some(normalize_codex(&tokens)))
}

/// Remove `status_line`, and `[tui]` too when nothing else remains in it.
/// Parameters: path - TOML file; an unconfigured file is not rewritten.
/// Returns: whether an assignment was removed, or a read or write error.
pub(crate) fn remove_tui(path: &Path) -> Result<bool, String> {
    trace!("path={path:?}");
    let mut lines = read_lines(path)?;
    let Some((table, status)) = locate(&lines).and_then(|table| table.status.clone().map(|status| (table, status))) else {
        return exit(Ok(false));
    };
    let end = table.end - status.len();
    lines.drain(status);
    if lines[table.header + 1..end].iter().all(|line| line.trim().is_empty()) {
        lines.drain(table.header..end);
    }
    write_text(path, &lines.concat(), Some(0o600))?;
    exit(Ok(true))
}
