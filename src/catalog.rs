//! Status-line fields, labels and defaults for every supported agent.

use crate::trace::{exit, trace};
use crate::render::SEGMENT_IDS;

pub(crate) const AGENTS: [&str; 7] = ["codex", "qwen", "openrouter", "nvidia", "claude", "grok", "cline"];
pub(crate) const CODEX_STYLE: [&str; 4] = ["codex", "qwen", "openrouter", "nvidia"];
pub(crate) const CODEX_FIELDS: [&str; 13] = [
    "model-with-reasoning",
    "current-dir",
    "context-remaining",
    "five-hour-limit",
    "weekly-limit",
    "run-state",
    "context-used",
    "codex-version",
    "pull-request-number",
    "branch-changes",
    "used-tokens",
    "total-input-tokens",
    "total-output-tokens",
];
const CODEX_OFF: [&str; 6] = [
    "five-hour-limit",
    "weekly-limit",
    "run-state",
    "context-used",
    "codex-version",
    "pull-request-number",
];
pub(crate) const LEGACY_CODEX: [&str; 8] = [
    "model-with-reasoning",
    "current-dir",
    "git-branch",
    "context-remaining",
    "branch-changes",
    "used-tokens",
    "total-input-tokens",
    "total-output-tokens",
];
pub(crate) const REMOVED: [&str; 2] = ["project-name", "git-branch"];
const GROK_FIELDS: [&str; 5] = ["model", "working-directory", "session-state", "context-usage", "tool-activity"];
const CLINE_FIELDS: [&str; 5] = ["model", "workspace", "context-window", "session-cost", "diff-stats"];

/// Copy static identifiers into the owned form used by saved selections.
/// Parameters: ids - canonical identifiers.
/// Returns: owned identifiers in the same order.
fn owned(ids: &[&str]) -> Vec<String> {
    trace!("ids={ids:?}");
    exit(ids.iter().map(|id| (*id).to_string()).collect())
}

/// List the fields a Codex-style agent shows until the user changes them.
/// Parameters: none.
/// Returns: default tokens in canonical order.
pub(crate) fn codex_defaults() -> Vec<String> {
    trace!("parameters=none");
    exit(CODEX_FIELDS.iter().filter(|token| !CODEX_OFF.contains(token)).map(|token| (*token).to_string()).collect())
}

/// List the default fields for one agent.
/// Parameters: agent - normalized agent identifier.
/// Returns: default identifiers, or none for an unknown agent.
pub(crate) fn defaults_for(agent: &str) -> Vec<String> {
    trace!("agent={agent:?}");
    let result = match agent {
        "codex" | "qwen" | "openrouter" | "nvidia" => codex_defaults(),
        // The 5-hour and weekly limits have a dedicated taskbar.
        "claude" => SEGMENT_IDS.iter().filter(|id| !matches!(**id, "five_hour" | "weekly")).map(|id| (*id).to_string()).collect(),
        "grok" => owned(&GROK_FIELDS),
        "cline" => owned(&CLINE_FIELDS),
        _ => Vec::new(),
    };
    exit(result)
}

/// Resolve an agent name or installer component ID to a supported agent.
/// Parameters: id - name such as `codex` or component ID such as `codex_tui`.
/// Returns: the canonical agent name, or None when unsupported.
pub(crate) fn find_agent(id: &str) -> Option<&'static str> {
    trace!("id={id:?}");
    let name = id.strip_suffix("_tui").unwrap_or(id);
    exit(AGENTS.into_iter().find(|agent| *agent == name))
}

/// Select the existing canonical field catalog for one supported agent.
/// Parameters: agent - normalized supported agent identifier.
/// Returns: field identifiers in canonical display order.
pub(crate) fn field_catalog(agent: &str) -> &'static [&'static str] {
    trace!("agent={agent:?}");
    let result: &'static [&'static str] = match agent {
        "codex" | "qwen" | "openrouter" | "nvidia" => &CODEX_FIELDS,
        "claude" => &SEGMENT_IDS,
        "grok" => &GROK_FIELDS,
        "cline" => &CLINE_FIELDS,
        _ => &[],
    };
    exit(result)
}

/// Resolve the original checklist labels from canonical field identifiers.
/// Parameters: agent - normalized agent; field - canonical field identifier.
/// Returns: the human-readable label, or the identifier for an unknown field.
pub(crate) fn field_label<'a>(agent: &str, field: &'a str) -> &'a str {
    trace!("agent={agent:?} field={field:?}");
    let result = match field {
        "model" if matches!(agent, "grok" | "cline") => "Active model",
        "model-with-reasoning" | "model" => "Model + reasoning effort",
        "current-dir" => "Current directory (active worktree)",
        "context-remaining" => "Context remaining",
        "five-hour-limit" | "five_hour" => "5-hour rate limit",
        "weekly-limit" | "weekly" => "Weekly rate limit",
        "run-state" => "Run state",
        "context-used" => "Context used",
        "codex-version" => "Codex version",
        "pull-request-number" => "Pull request number",
        "branch-changes" => "Branch changes",
        "used-tokens" => "Used tokens",
        "total-input-tokens" => "Total input tokens",
        "total-output-tokens" => "Total output tokens",
        "project" => "Repository / workspace",
        "context" => "Context window",
        "diff" => "Diff line count",
        "tokens" => "Token in/out counts",
        "cost" => "Session cost",
        "working-directory" => "Working directory",
        "session-state" => "Session / turn state",
        "context-usage" => "Context usage",
        "tool-activity" => "Tool activity indicator",
        "workspace" => "Workspace / project",
        "context-window" => "Context window usage",
        "session-cost" => "Session cost",
        "diff-stats" => "Diff line statistics",
        other => other,
    };
    exit(result)
}
