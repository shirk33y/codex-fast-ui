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
    pub styled_text: String,
    pub truncated: bool,
    pub total_lines: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalStyledSpan {
    pub text: String,
    pub class: String,
}

/// Sanitize and cap terminal output for the default expanded command view.
pub fn terminal_preview(input: &str, max_lines: usize, max_chars: usize) -> TerminalPreview {
    let normalized = input.replace('\r', "");
    let clean = strip_ansi(input);
    let total_lines = clean.lines().count();
    if total_lines <= max_lines && clean.chars().count() <= max_chars {
        return TerminalPreview {
            text: clean,
            styled_text: normalized,
            truncated: false,
            total_lines,
        };
    }

    let styled_text = recent_lines(&normalized, max_lines);
    let mut text = strip_ansi(&styled_text);

    if text.chars().count() > max_chars {
        text = format!("...{}", tail_chars(&text, max_chars));
    }
    let styled_text = if strip_ansi(&styled_text).chars().count() > max_chars {
        text.clone()
    } else {
        styled_text
    };

    TerminalPreview {
        text,
        styled_text,
        truncated: true,
        total_lines,
    }
}

pub fn terminal_styled_spans(input: &str) -> Vec<TerminalStyledSpan> {
    let mut spans = Vec::new();
    let mut chars = input.chars().peekable();
    let mut style = TerminalStyle::default();

    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    let mut sequence = String::new();
                    while let Some(next) = chars.next() {
                        if matches!(next, '@'..='~') {
                            if next == 'm' {
                                style.apply_sgr(&sequence);
                            }
                            break;
                        }
                        sequence.push(next);
                    }
                }
                Some(']') => {
                    let _ = chars.next();
                    let mut prev_was_esc = false;
                    while let Some(next) = chars.next() {
                        if next == '\x07' || (prev_was_esc && next == '\\') {
                            break;
                        }
                        prev_was_esc = next == '\x1b';
                    }
                }
                _ => {}
            }
            continue;
        }

        if c == '\r' {
            continue;
        }
        push_styled_char(&mut spans, c, style.class_name());
    }

    spans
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

fn recent_lines(input: &str, max_lines: usize) -> String {
    input
        .lines()
        .rev()
        .take(max_lines)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n")
}

fn push_styled_char(spans: &mut Vec<TerminalStyledSpan>, c: char, class: String) {
    if let Some(last) = spans.last_mut().filter(|span| span.class == class) {
        last.text.push(c);
        return;
    }
    spans.push(TerminalStyledSpan {
        text: c.to_string(),
        class,
    });
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct TerminalStyle {
    fg: Option<AnsiColor>,
    bold: bool,
}

impl TerminalStyle {
    fn apply_sgr(&mut self, sequence: &str) {
        let codes = if sequence.is_empty() {
            vec![0]
        } else {
            sequence
                .split(';')
                .map(|part| part.parse::<u16>().unwrap_or(0))
                .collect::<Vec<_>>()
        };
        let mut idx = 0;
        while idx < codes.len() {
            match codes[idx] {
                0 => *self = Self::default(),
                1 => self.bold = true,
                22 => self.bold = false,
                30..=37 | 90..=97 => self.fg = AnsiColor::from_sgr(codes[idx]),
                39 => self.fg = None,
                38 if codes.get(idx + 1) == Some(&5) => {
                    if let Some(color) = codes
                        .get(idx + 2)
                        .and_then(|code| AnsiColor::from_8bit(*code))
                    {
                        self.fg = Some(color);
                    }
                    idx += 2;
                }
                38 if codes.get(idx + 1) == Some(&2) => {
                    idx += 4;
                }
                _ => {}
            }
            idx += 1;
        }
    }

    fn class_name(&self) -> String {
        let mut classes = Vec::new();
        if let Some(fg) = self.fg {
            classes.push(fg.class_name());
        }
        if self.bold {
            classes.push("cfu-ansi-bold");
        }
        classes.join(" ")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AnsiColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
}

impl AnsiColor {
    fn from_sgr(code: u16) -> Option<Self> {
        match code {
            30 => Some(Self::Black),
            31 => Some(Self::Red),
            32 => Some(Self::Green),
            33 => Some(Self::Yellow),
            34 => Some(Self::Blue),
            35 => Some(Self::Magenta),
            36 => Some(Self::Cyan),
            37 => Some(Self::White),
            90 => Some(Self::BrightBlack),
            91 => Some(Self::BrightRed),
            92 => Some(Self::BrightGreen),
            93 => Some(Self::BrightYellow),
            94 => Some(Self::BrightBlue),
            95 => Some(Self::BrightMagenta),
            96 => Some(Self::BrightCyan),
            97 => Some(Self::BrightWhite),
            _ => None,
        }
    }

    fn from_8bit(code: u16) -> Option<Self> {
        match code {
            0 => Some(Self::Black),
            1 => Some(Self::Red),
            2 => Some(Self::Green),
            3 => Some(Self::Yellow),
            4 => Some(Self::Blue),
            5 => Some(Self::Magenta),
            6 => Some(Self::Cyan),
            7 => Some(Self::White),
            8 => Some(Self::BrightBlack),
            9 => Some(Self::BrightRed),
            10 => Some(Self::BrightGreen),
            11 => Some(Self::BrightYellow),
            12 => Some(Self::BrightBlue),
            13 => Some(Self::BrightMagenta),
            14 => Some(Self::BrightCyan),
            15 => Some(Self::BrightWhite),
            _ => None,
        }
    }

    fn class_name(self) -> &'static str {
        match self {
            Self::Black => "cfu-ansi-black",
            Self::Red => "cfu-ansi-red",
            Self::Green => "cfu-ansi-green",
            Self::Yellow => "cfu-ansi-yellow",
            Self::Blue => "cfu-ansi-blue",
            Self::Magenta => "cfu-ansi-magenta",
            Self::Cyan => "cfu-ansi-cyan",
            Self::White => "cfu-ansi-white",
            Self::BrightBlack => "cfu-ansi-bright-black",
            Self::BrightRed => "cfu-ansi-bright-red",
            Self::BrightGreen => "cfu-ansi-bright-green",
            Self::BrightYellow => "cfu-ansi-bright-yellow",
            Self::BrightBlue => "cfu-ansi-bright-blue",
            Self::BrightMagenta => "cfu-ansi-bright-magenta",
            Self::BrightCyan => "cfu-ansi-bright-cyan",
            Self::BrightWhite => "cfu-ansi-bright-white",
        }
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
        assert_eq!(preview.styled_text, "\x1b[31merror\x1b[0m");
        assert!(!preview.truncated);
    }

    #[test]
    fn terminal_preview_matches_command_view_default_bounds() {
        let input = (0..15)
            .map(|i| format!("\x1b[32mline{i}\x1b[0m"))
            .collect::<Vec<_>>()
            .join("\n");
        let preview = terminal_preview(&input, 12, 2400);

        assert!(preview.truncated);
        assert_eq!(preview.total_lines, 15);
        assert_eq!(preview.text.lines().next(), Some("line3"));
        assert_eq!(preview.text.lines().last(), Some("line14"));
        assert_eq!(preview.text.lines().count(), 12);
    }

    #[test]
    fn terminal_preview_truncates_utf8_without_panicking() {
        let preview = terminal_preview(&"ż".repeat(3000), 12, 11);

        assert!(preview.truncated);
        assert_eq!(preview.text, format!("...{}", "ż".repeat(11)));
    }

    #[test]
    fn terminal_styled_spans_preserve_sgr_boundaries() {
        let spans = terminal_styled_spans("\x1b[31mred\x1b[0m+plain");

        assert_eq!(
            spans,
            vec![
                TerminalStyledSpan {
                    text: "red".to_string(),
                    class: "cfu-ansi-red".to_string(),
                },
                TerminalStyledSpan {
                    text: "+plain".to_string(),
                    class: String::new(),
                },
            ]
        );
    }

    #[test]
    fn terminal_styled_spans_reset_plain_text_after_colored_prefix() {
        let spans = terminal_styled_spans("\x1b[94;1m1. \x1b[22;39mHello world");

        assert_eq!(spans[0].text, "1. ");
        assert_eq!(spans[0].class, "cfu-ansi-bright-blue cfu-ansi-bold");
        assert_eq!(spans[1].text, "Hello world");
        assert_eq!(spans[1].class, "");
    }

    #[test]
    fn terminal_preview_keeps_ansi_for_recent_lines() {
        let input = (0..15)
            .map(|i| format!("\x1b[32mline{i}\x1b[0m"))
            .collect::<Vec<_>>()
            .join("\n");
        let preview = terminal_preview(&input, 12, 2400);
        let spans = terminal_styled_spans(&preview.styled_text);

        assert!(preview.truncated);
        assert_eq!(preview.text.lines().next(), Some("line3"));
        assert!(spans.iter().any(|span| span.class == "cfu-ansi-green"));
        assert_eq!(strip_ansi(&preview.styled_text).lines().count(), 12);
    }
}
