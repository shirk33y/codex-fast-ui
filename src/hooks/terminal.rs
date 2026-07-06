/// Port of pocket-codex's strip_ansi (char-wise, regex-free)
/// Strips ANSI escape codes from terminal output
pub fn strip_ansi(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Skip ANSI escape sequence
            if chars.peek() == Some(&'[') {
                let _ = chars.next(); // consume '['

                // Skip until we hit a termination character
                while let Some(&next) = chars.peek() {
                    let _ = chars.next();
                    if matches!(next, '@'..='~') {
                        break;
                    }
                }
            }
            // Skip CSI sequences too
            else if chars.peek() == Some(&']') {
                let _ = chars.next(); // consume ']'

                // Skip until ST (ESC \ or BEL)
                let mut prev_was_esc = false;
                while let Some(&next) = chars.peek() {
                    let _ = chars.next();
                    if next == '\x07' || (prev_was_esc && next == '\\') {
                        break;
                    }
                    prev_was_esc = next == '\x1b';
                }
            }
        } else if c == '\r' {
            // Skip carriage returns (keep newlines)
            continue;
        } else {
            result.push(c);
        }
    }

    result
}

/// Port of opencode's collapseToolOutput
/// Truncates terminal output to max 10 lines / 2000 chars
#[allow(dead_code)]
pub fn collapse_tool_output(input: &str) -> (String, bool) {
    let lines: Vec<&str> = input.lines().collect();
    let max_lines = 10;
    let max_chars = 2000;

    if lines.len() <= max_lines && input.chars().count() <= max_chars {
        (input.to_string(), false)
    } else {
        let truncated = if input.chars().count() > max_chars {
            format!("{}...", head_chars(input, max_chars.saturating_sub(3)))
        } else {
            lines
                .iter()
                .take(max_lines)
                .copied()
                .collect::<Vec<_>>()
                .join("\n")
        };

        (truncated, true)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalPreview {
    pub text: String,
    pub truncated: bool,
    pub total_lines: usize,
}

/// Sanitize and cap terminal output for the default expanded command view.
pub fn terminal_preview(input: &str, max_lines: usize, max_chars: usize) -> TerminalPreview {
    let clean = strip_ansi(input);
    let total_lines = clean.lines().count();
    if total_lines <= max_lines && clean.chars().count() <= max_chars {
        return TerminalPreview {
            text: clean,
            truncated: false,
            total_lines,
        };
    }

    let mut text = clean
        .lines()
        .rev()
        .take(max_lines)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n");

    if text.chars().count() > max_chars {
        text = format!("...{}", tail_chars(&text, max_chars));
    }

    TerminalPreview {
        text,
        truncated: true,
        total_lines,
    }
}

#[allow(dead_code)]
fn head_chars(input: &str, max_chars: usize) -> String {
    input.chars().take(max_chars).collect()
}

fn tail_chars(input: &str, max_chars: usize) -> String {
    let char_count = input.chars().count();
    input
        .chars()
        .skip(char_count.saturating_sub(max_chars))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_ansi_colors() {
        let input = "\x1b[31mError:\x1b[0m \x1b[1mbold\x1b[0m text";
        let result = strip_ansi(input);
        assert_eq!(result, "Error: bold text");
    }

    #[test]
    fn test_strip_ansi_csi() {
        let input = "Normal\x1b[2K\x1b[1Gtext";
        let result = strip_ansi(input);
        assert_eq!(result, "Normaltext");
    }

    #[test]
    fn test_strip_ansi_osc() {
        let input = "Text\x1b]0;Window Title\x07more";
        let result = strip_ansi(input);
        assert_eq!(result, "Textmore");
    }

    #[test]
    fn test_collapse_short_output() {
        let input = "line1\nline2\nline3";
        let (result, collapsed) = collapse_tool_output(input);
        assert!(!collapsed);
        assert_eq!(result, input);
    }

    #[test]
    fn test_collapse_long_lines() {
        let input = (0..15)
            .map(|i| format!("line{}", i))
            .collect::<Vec<_>>()
            .join("\n");
        let (result, collapsed) = collapse_tool_output(&input);
        assert!(collapsed);
        assert_eq!(result.lines().count(), 10);
    }

    #[test]
    fn test_collapse_long_chars() {
        let input = "a".repeat(2500);
        let (result, collapsed) = collapse_tool_output(&input);
        assert!(collapsed);
        assert!(result.len() <= 2000);
        assert!(result.ends_with("..."));
    }

    #[test]
    fn terminal_preview_keeps_recent_lines() {
        let input = (0..16)
            .map(|i| format!("line{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let preview = terminal_preview(&input, 12, 2000);

        assert!(preview.truncated);
        assert_eq!(preview.total_lines, 16);
        assert_eq!(preview.text.lines().next(), Some("line4"));
        assert_eq!(preview.text.lines().last(), Some("line15"));
        assert_eq!(preview.text.lines().count(), 12);
    }

    #[test]
    fn terminal_preview_strips_ansi_before_capping() {
        let preview = terminal_preview("\x1b[31merror\x1b[0m", 12, 2000);

        assert_eq!(preview.text, "error");
        assert!(!preview.truncated);
    }

    #[test]
    fn terminal_preview_truncates_utf8_without_panicking() {
        let preview = terminal_preview(&"ż".repeat(3000), 12, 11);

        assert!(preview.truncated);
        assert_eq!(preview.text, format!("...{}", "ż".repeat(11)));
    }
}
