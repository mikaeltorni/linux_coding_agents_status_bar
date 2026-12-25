//! Interactive field checklist with a live simulated preview.

use crate::trace::{exit, trace};
use crate::catalog::{field_catalog, field_label, find_agent};
use crate::field_terminal::{self, Key, RawTerminal};
use crate::preview::preview_agent;
use crate::selections::{fields_for, load_document, save_document, selection_path};
use serde_json::json;
use std::io::{self, IsTerminal, Write};

/// Draw the field rows, current preview and footer in their original order.
/// Parameters: agent - normalized agent; row - focused row; fields - current selections.
/// Returns: None on success or a terminal output error.
fn render_field_menu(agent: &str, row: usize, fields: &[String]) -> Result<(), String> {
    trace!("agent={agent:?} row={row:?} fields={fields:?}");
    let title = match agent {
        "codex" => "Codex status bar fields",
        "qwen" => "Qwen (local Codex) status bar fields",
        "claude" => "Claude Code status bar segments",
        "grok" => "Grok native TUI display (reference)",
        "cline" => "Cline native TUI display (reference)",
        other => other,
    };
    let mut screen = format!("\x1b[2J\x1b[H  {title}\n");
    if matches!(agent, "grok" | "cline") {
        screen.push_str("  Grok/Cline expose no writable status_line keys; toggles affect preview only.\n\n");
    } else {
        screen.push_str("  Toggle fields with SPACE. ENTER saves, q cancels.\n\n");
    }
    for (index, field) in field_catalog(agent).iter().enumerate() {
        let mark = if row == index { "›" } else { " " };
        let box_mark = if fields.iter().any(|selected| selected == field) { "[x]" } else { "[ ]" };
        let label = field_label(agent, field);
        screen.push_str(&format!("   {mark} {box_mark} {label}\n"));
    }
    let preview = preview_agent(agent, fields);
    let preview = if preview.is_empty() { "(empty)" } else { &preview };
    screen.push_str(&format!("\n  Preview: {preview}\n\n  [↑/↓] move  [space] toggle  [enter] save  [q] cancel\n"));
    // Raw mode disables output newline conversion; emit explicit terminal CRLF.
    io::stdout().write_all(screen.replace('\n', "\r\n").as_bytes()).map_err(|err| err.to_string())?;
    exit(io::stdout().flush().map_err(|err| err.to_string()))
}

/// Run the interactive checklist or retain silent non-TTY materialization.
/// Parameters: agent - normalized agent; home - optional target home.
/// Returns: zero after save, one on cancellation, or an operation error.
pub(crate) fn configure_fields(agent: &str, home: Option<&str>) -> Result<i32, String> {
    trace!("agent={agent:?} home={home:?}");
    let agent = find_agent(agent).ok_or_else(|| format!("unknown agent: {agent}"))?.to_string();
    let path = selection_path(home);
    let mut doc = load_document(&path);
    let mut fields = fields_for(&agent, &path);
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        doc.insert(agent, json!(fields));
        save_document(&doc, &path)?;
        return exit(Ok(0));
    }
    let _terminal = RawTerminal::enter()?;
    let catalog = field_catalog(&agent);
    let mut row = 0_usize;
    loop {
        render_field_menu(&agent, row, &fields)?;
        match field_terminal::read_key()? {
            Key::Up => row = row.saturating_sub(1),
            Key::Down => row = (row + 1).min(catalog.len().saturating_sub(1)),
            Key::Toggle => {
                let field = catalog[row];
                if fields.iter().any(|selected| selected == field) {
                    fields.retain(|selected| selected != field);
                } else {
                    fields.push(field.to_string());
                }
                doc.insert(agent.clone(), json!(fields));
                save_document(&doc, &path)?;
            }
            Key::Save => {
                doc.insert(agent, json!(fields));
                save_document(&doc, &path)?;
                return exit(Ok(0));
            }
            Key::Cancel => return exit(Ok(1)),
            Key::Ignore => {},
        }
    }
}
