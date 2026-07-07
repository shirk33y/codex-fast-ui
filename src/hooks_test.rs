#[cfg(test)]
mod tests {
    #[test]
    fn test_strip_ansi_colors() {
        use crate::hooks::terminal::strip_ansi;
        let input = "\x1b[31mError:\x1b[0m \x1b[1mbold\x1b[0m text";
        let result = strip_ansi(input);
        assert_eq!(result, "Error: bold text");
    }

    #[test]
    fn test_strip_ansi_csi() {
        use crate::hooks::terminal::strip_ansi;
        let input = "Normal\x1b[2K\x1b[1Gtext";
        let result = strip_ansi(input);
        assert_eq!(result, "Normaltext");
    }

    #[test]
    fn test_strip_ansi_osc() {
        use crate::hooks::terminal::strip_ansi;
        let input = "Text\x1b]0;Window Title\x07more";
        let result = strip_ansi(input);
        assert_eq!(result, "Textmore");
    }

    #[test]
    fn test_collapse_short_output() {
        use crate::hooks::terminal::collapse_tool_output;
        let input = "line1\nline2\nline3";
        let (result, collapsed) = collapse_tool_output(input);
        assert!(!collapsed);
        assert_eq!(result, input);
    }

    #[test]
    fn test_collapse_long_lines() {
        use crate::hooks::terminal::collapse_tool_output;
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
        use crate::hooks::terminal::collapse_tool_output;
        let input = "a".repeat(2500);
        let (result, collapsed) = collapse_tool_output(&input);
        assert!(collapsed);
        assert!(result.len() <= 2000);
        assert!(result.ends_with("..."));
    }
}
