#!/usr/bin/env bash
# status_bar_install_lib.sh - functions named by installer/components.sh.
#
# The installer framework calls these by name, so they stay in Bash. The work
# itself is done by `status-bar-tools` (see src/).

# Build claude-status-bar in the source checkout.
# run_as_target rewrites HOME to TARGET_HOME, which hides rustup's default
# toolchain. Use the invoker's cargo when it is already on PATH. Bootstrap
# Rust into TARGET_HOME only when cargo is missing.
# Parameters: none. Returns: zero after a successful build.
_sb_build_claude_status_bar() {
  if command -v cargo >/dev/null 2>&1; then
    cargo build --manifest-path "$REPO_DIR/Cargo.toml" --locked --release
    return
  fi
  local build_path bootstrap
  build_path="$TARGET_HOME/.cargo/bin:$PATH"
  if ! run_as_target env PATH="$build_path" CARGO_HOME="$TARGET_HOME/.cargo" \
      RUSTUP_HOME="$TARGET_HOME/.rustup" sh -c 'command -v cargo >/dev/null'; then
    bootstrap=$(mktemp)
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$bootstrap"
    chmod 644 "$bootstrap"
    if ! run_as_target env CARGO_HOME="$TARGET_HOME/.cargo" RUSTUP_HOME="$TARGET_HOME/.rustup" \
        sh "$bootstrap" -y --profile minimal --no-modify-path; then
      rm -f "$bootstrap"
      return 1
    fi
    rm -f "$bootstrap"
  fi
  run_as_target env PATH="$build_path" CARGO_HOME="$TARGET_HOME/.cargo" \
    RUSTUP_HOME="$TARGET_HOME/.rustup" \
    cargo build --manifest-path "$REPO_DIR/Cargo.toml" --locked --release
}

# Build the tools once per installer run.
# Parameters: none. Returns: zero, or the failed build's status.
_sb_prepare_tools() {
  printf 'parameters=none\n' >&2
  if [[ -z "${_SB_TOOLS_BUILT:-}" ]]; then
    _sb_build_claude_status_bar || { msg "ERROR: Rust status bar build failed"; return 1; }
    _SB_TOOLS_BUILT=1
  fi
  printf 'built=%s\n' "$_SB_TOOLS_BUILT" >&2
}

# Run a tool command as the target user.
# Parameters: $@ - status-bar-tools arguments. Returns: the command's status.
_sb_run_tools() {
  _sb_prepare_tools || return 1
  run_as_target env TARGET_HOME="$TARGET_HOME" "$REPO_DIR/target/release/status-bar-tools" "$@"
}

# Install or remove one agent and show the tool's messages.
# Parameters: $1 - install or uninstall; $2 - agent. Returns: the command's status.
_sb_component() {
  printf 'action=%s agent=%s\n' "$1" "$2" >&2
  local output line
  # Build outside the substitution so its result is remembered.
  _sb_prepare_tools || return 1
  output="$(_sb_run_tools component "$1" "$2" "$TARGET_HOME")" || return 1
  while IFS= read -r line; do msg "$line"; done <<< "$output"
  printf 'status=0\n' >&2
}

# Open one agent's field checklist.
# Parameters: $1 - agent. Returns: the checklist's status.
_sb_configure() {
  _sb_run_tools field configure "$1" "$TARGET_HOME"
}

# Read an optional preview without compiling or installing during discovery.
# Parameters: $1 - component identifier. Returns: zero and any available preview text.
_sb_preview_status() {
  printf 'component=%s\n' "$1" >&2
  local tools="$REPO_DIR/target/release/status-bar-tools" result=""
  if [[ -x "$tools" ]]; then result="$("$tools" preview component "$1" "$TARGET_HOME" 2>/dev/null || true)"; fi
  printf '%s' "$result"
  printf '%s\n' "$result" >&2
}

# Check whether a Codex-style home has a status line.
# Parameters: $1 - directory under the target home. Returns: zero when wired.
_sb_codex_detected() {
  local config="$TARGET_HOME/$1/config.toml"
  [[ -f "$config" ]] && grep -q 'status_line' "$config"
}

# Functions named in the component manifest.
# Parameters: none for each. Returns: the shared function's status.
status_bar_install_codex() { _sb_component install codex; }
status_bar_uninstall_codex() { _sb_component uninstall codex; }
status_bar_configure_codex_fields() { _sb_configure codex; }
status_bar_codex_preview_status() { _sb_preview_status codex_tui; }
detect_codex_tui() { _sb_codex_detected .codex; }

status_bar_install_qwen() { _sb_component install qwen; }
status_bar_uninstall_qwen() { _sb_component uninstall qwen; }
status_bar_configure_qwen_fields() { _sb_configure qwen; }
status_bar_qwen_preview_status() { _sb_preview_status qwen_tui; }
detect_qwen_tui() { _sb_codex_detected .codex-qwen; }

status_bar_install_openrouter() { _sb_component install openrouter; }
status_bar_uninstall_openrouter() { _sb_component uninstall openrouter; }
status_bar_configure_openrouter_fields() { _sb_configure openrouter; }
status_bar_openrouter_preview_status() { _sb_preview_status openrouter_tui; }
detect_openrouter_tui() { _sb_codex_detected .codex-openrouter; }

status_bar_install_nvidia() { _sb_component install nvidia; }
status_bar_uninstall_nvidia() { _sb_component uninstall nvidia; }
status_bar_configure_nvidia_fields() { _sb_configure nvidia; }
status_bar_nvidia_preview_status() { _sb_preview_status nvidia_tui; }
detect_nvidia_tui() { _sb_codex_detected .codex-nvidia; }

status_bar_install_claude() { _sb_component install claude; }
status_bar_uninstall_claude() { _sb_component uninstall claude; }
status_bar_configure_claude_fields() { _sb_configure claude; }
status_bar_claude_preview_status() { _sb_preview_status claude_tui; }
detect_claude_tui() {
  [[ -x "$TARGET_HOME/.claude/claude-status-bar" && -f "$TARGET_HOME/.claude/claude-status-bar.conf" ]]
}

status_bar_install_grok() { _sb_component install grok; }
status_bar_uninstall_grok() { _sb_component uninstall grok; }
status_bar_configure_grok_fields() { _sb_configure grok; }
status_bar_grok_preview_status() { _sb_preview_status grok_tui; }
detect_grok_tui() { run_as_target bash -lc 'command -v grok >/dev/null'; }

status_bar_install_cline() { _sb_component install cline; }
status_bar_uninstall_cline() { _sb_component uninstall cline; }
status_bar_configure_cline_fields() { _sb_configure cline; }
status_bar_cline_preview_status() { _sb_preview_status cline_tui; }
detect_cline_tui() { run_as_target bash -lc 'command -v cline >/dev/null'; }

# Register shared menu preview hooks (submenu + aggregate).
# Parameters: none. Returns: zero.
status_bar_wrap_component_menu_preview() {
  # shellcheck source=lib/status_bar_menu_hooks.sh
  source "$REPO_DIR/lib/status_bar_menu_hooks.sh"
  CAS_REPO_DIR="$REPO_DIR"
  status_bar_register_menu_preview_hooks
}
