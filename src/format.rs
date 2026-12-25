//! Compact token and reset-time formatting for the status line.

use crate::trace::{exit_private, trace};
use chrono::{Local, TimeZone};

/// Format a token count the way Python `int()` then the k/M thresholds do.
///
/// Fractional numbers truncate toward zero. Non-numeric text returns an empty
/// string. `None` and booleans are invalid.
/// Parameters: value - JSON count.
/// Returns: the short text, empty when invalid.
pub fn format_tokens(value: &serde_json::Value) -> String {
    trace!("value=<redacted payload>");
    let Some(count) = token_count(value) else {
        return exit_private("session", String::new());
    };
    if count >= 1_000_000 {
        return exit_private("session", format!("{:.1}M", count as f64 / 1_000_000.0));
    }
    if count >= 1_000 {
        return exit_private("session", format!("{:.1}k", count as f64 / 1_000.0));
    }
    exit_private("session", count.to_string())
}

/// Truncate a finite number toward zero into a token count.
/// Parameters: value - JSON count.
/// Returns: the whole count, or None.
pub fn token_count(value: &serde_json::Value) -> Option<i64> {
    trace!("value=<redacted payload>");
    let result = match value {
        serde_json::Value::Number(number) => {
            if let Some(integer) = number.as_i64() {
                return exit_private("session", Some(integer));
            }
            number.as_f64().map(|value| value.trunc() as i64)
        }
        serde_json::Value::String(text) => text.parse::<i64>().ok(),
        _ => None,
    };
    exit_private("session", result)
}

/// Format a Unix reset timestamp as time remaining from `now_secs`.
/// Parameters: value - Unix timestamp; now_secs - current time.
/// Returns: the remaining time, empty when invalid.
pub fn format_reset(value: &serde_json::Value, now_secs: i64) -> String {
    trace!("value=<redacted payload> now_secs={now_secs:?}");
    let Some(stamp) = token_count(value) else {
        return exit_private("session", String::new());
    };
    let remaining = stamp - now_secs;
    if remaining <= 0 {
        return exit_private("session", "now".to_string());
    }
    let hours = remaining / 3600;
    let minutes = (remaining % 3600) / 60;
    let result = if hours > 0 {
        format!("{hours}h{minutes:02}m")
    } else {
        format!("{minutes}m")
    };
    exit_private("session", result)
}

/// Format a Unix reset timestamp as a local weekday and clock time.
/// Parameters: value - Unix timestamp.
/// Returns: the local day and time, empty when invalid.
pub fn format_reset_day(value: &serde_json::Value) -> String {
    trace!("value=<redacted payload>");
    let Some(stamp) = token_count(value) else {
        return exit_private("session", String::new());
    };
    let result = Local
        .timestamp_opt(stamp, 0)
        .single()
        .map(|moment| moment.format("%a %H:%M").to_string())
        .unwrap_or_default();
    exit_private("session", result)
}

#[cfg(test)]
mod tests {
    use super::{format_reset, format_reset_day, format_tokens};
    use serde_json::json;

    /// Formats plain thousands and millions.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn formats_plain_thousands_and_millions() {
        println!("parameters=none");
        assert_eq!(format_tokens(&json!(999)), "999");
        assert_eq!(format_tokens(&json!(1000)), "1.0k");
        assert_eq!(format_tokens(&json!(63249)), "63.2k");
        assert_eq!(format_tokens(&json!(1_000_000)), "1.0M");
        println!("None");
    }

    /// Truncates fractional tokens before formatting.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn truncates_fractional_tokens_before_formatting() {
        println!("parameters=none");
        assert_eq!(format_tokens(&json!(999.9)), "999");
        println!("None");
    }

    /// Rejects invalid token count.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn rejects_invalid_token_count() {
        println!("parameters=none");
        assert_eq!(format_tokens(&json!("not-a-number")), "");
        println!("None");
    }

    /// Formats hours minutes and expired resets.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn formats_hours_minutes_and_expired_resets() {
        println!("parameters=none");
        assert_eq!(format_reset(&json!(1000 + 2 * 3600 + 13 * 60), 1000), "2h13m");
        assert_eq!(format_reset(&json!(1000 + 59 * 60), 1000), "59m");
        assert_eq!(format_reset(&json!(1000), 1000), "now");
        println!("None");
    }

    /// Rejects invalid reset timestamp.
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn rejects_invalid_reset_timestamp() {
        println!("parameters=none");
        assert_eq!(format_reset(&json!("invalid"), 1000), "");
        assert_eq!(format_reset_day(&json!(null)), "");
        println!("None");
    }
}
