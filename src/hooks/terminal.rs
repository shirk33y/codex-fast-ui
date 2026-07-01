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
pub fn collapse_tool_output(input: &str) -> (String, bool) {
    let lines: Vec<&str> = input.lines().collect();
    let max_lines = 10;
    let max_chars = 2000;

    if lines.len() <= max_lines && input.len() <= max_chars {
        (input.to_string(), false)
    } else {
        let truncated = if input.len() > max_chars {
            format!("{}...", &input[..max_chars.saturating_sub(3)])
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
}
