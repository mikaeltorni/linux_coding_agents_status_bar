//! Fixture-based status-line previews for each agent.

use crate::trace::{exit, trace};
use crate::catalog::find_agent;
use crate::selections::{fields_for, selection_path};
use crate::render::{build_status_line, Selection};
use serde_json::json;
use std::collections::HashMap;

/// Render one agent's saved selection against its fixture.
/// Parameters: id - agent or component ID; home - optional target home.
/// Returns: the preview line, or empty text for an unknown agent.
pub(crate) fn preview_component(id: &str, home: Option<&str>) -> String {
    trace!("id={id:?} home={home:?}");
    let Some(agent) = find_agent(id) else {
        return exit(String::new());
    };
    exit(preview_agent(agent, &fields_for(agent, &selection_path(home))))
}

/// Render every non-empty agent preview in menu order.
/// Parameters: home - optional target home.
/// Returns: one labelled line per agent.
pub(crate) fn preview_aggregate(home: Option<&str>) -> String {
    trace!("home={home:?}");
    let labels = [
        ("codex", "Codex"),
        ("qwen", "Qwen"),
        ("openrouter", "OpenRouter"),
        ("nvidia", "NVIDIA"),
        ("claude", "Claude"),
        ("grok", "Grok"),
        ("cline", "Cline"),
    ];
    let result = labels
        .iter()
        .filter_map(|(agent, label)| {
            let line = preview_component(agent, home);
            if line.is_empty() { None } else { Some(format!("[{label}] {line}")) }
        })
        .collect::<Vec<_>>()
        .join("\n");
    exit(result)
}

/// Render simulated fields for one agent.
/// Parameters: agent - normalized agent; fields - selected fields.
/// Returns: the preview line.
pub(crate) fn preview_agent(agent: &str, fields: &[String]) -> String {
    trace!("agent={agent:?} fields={fields:?}");
    if agent == "claude" {
        let now = 1_700_000_000_i64;
        let data = json!({
            "model": {"display_name": "Opus"},
            "effort": {"level": "low"},
            "workspace": {"project_dir": "/home/u/claude_code_status_bar"},
            "context_window": {"total_input_tokens": 63249, "total_output_tokens": 5120, "context_window_size": 200000, "used_percentage": 31},
            "rate_limits": {"five_hour": {"used_percentage": 10, "resets_at": 99999999999_i64}, "seven_day": {"used_percentage": 40, "resets_at": 99999999999_i64}},
            "cost": {"total_lines_added": 120, "total_lines_removed": 8, "total_cost_usd": 1.42}
        });
        return exit(build_status_line(&data, &Selection::Only(fields.to_vec()), now, None));
    }
    let fixture = match agent {
        "qwen" => qwen_fixture(),
        "openrouter" => openrouter_fixture(),
        "nvidia" => nvidia_fixture(),
        "grok" => grok_fixture(),
        "cline" => cline_fixture(),
        _ => codex_fixture(),
    };
    exit(fields.iter().filter_map(|token| fixture.get(token).cloned()).collect::<Vec<_>>().join(" · "))
}

/// Supply simulated codex field values.
/// Parameters: none.
/// Returns: sample text by field.
fn codex_fixture() -> HashMap<String, String> {
    trace!("parameters=none");
    let result = HashMap::from_iter([
        ("model-with-reasoning", "gpt-5.5 · low"),
        ("current-dir", "claude_code_status_bar"),
        ("context-remaining", "69% ctx"),
        ("five-hour-limit", "5h:90%"),
        ("weekly-limit", "wk:60%"),
        ("run-state", "idle"),
        ("context-used", "63.2k/200.0k"),
        ("codex-version", "codex 0.42"),
        ("pull-request-number", "PR #128"),
        ("branch-changes", "+12/-3"),
        ("used-tokens", "63.2k used"),
        ("total-input-tokens", "in:58.1k"),
        ("total-output-tokens", "out:5.1k"),
    ].into_iter().map(|(key, value)| (key.to_string(), value.to_string())));
    exit(result)
}

/// Supply simulated qwen field values.
/// Parameters: none.
/// Returns: sample text by field.
fn qwen_fixture() -> HashMap<String, String> {
    trace!("parameters=none");
    let mut fixture = codex_fixture();
    fixture.insert("model-with-reasoning".to_string(), "ornstein3.6-35b · high".to_string());
    fixture.insert("current-dir".to_string(), "agent_command_center".to_string());
    fixture.insert("context-remaining".to_string(), "42% ctx".to_string());
    exit(fixture)
}

/// Supply simulated openrouter field values.
/// Parameters: none.
/// Returns: sample text by field.
fn openrouter_fixture() -> HashMap<String, String> {
    trace!("parameters=none");
    let mut fixture = qwen_fixture();
    fixture.insert("model-with-reasoning".to_string(), "nvidia/nemotron-3-ultra-550b-a55b:free · high".to_string());
    exit(fixture)
}

/// Supply simulated nvidia field values.
/// Parameters: none.
/// Returns: sample text by field.
fn nvidia_fixture() -> HashMap<String, String> {
    trace!("parameters=none");
    let mut fixture = qwen_fixture();
    fixture.insert("model-with-reasoning".to_string(), "deepseek-ai/deepseek-v4-pro · high".to_string());
    exit(fixture)
}

/// Supply simulated grok field values.
/// Parameters: none.
/// Returns: sample text by field.
fn grok_fixture() -> HashMap<String, String> {
    trace!("parameters=none");
    let result = HashMap::from_iter([
        ("model", "grok-build"),
        ("working-directory", "installation_scripts"),
        ("session-state", "ready"),
        ("context-usage", "18% ctx"),
        ("tool-activity", "2 tools"),
    ].into_iter().map(|(key, value)| (key.to_string(), value.to_string())));
    exit(result)
}

/// Supply simulated cline field values.
/// Parameters: none.
/// Returns: sample text by field.
fn cline_fixture() -> HashMap<String, String> {
    trace!("parameters=none");
    let result = HashMap::from_iter([
        ("model", "claude-sonnet-4"),
        ("workspace", "linux_programming_setup"),
        ("context-window", "41% ctx"),
        ("session-cost", "$0.84"),
        ("diff-stats", "+45/-6"),
    ].into_iter().map(|(key, value)| (key.to_string(), value.to_string())));
    exit(result)
}
