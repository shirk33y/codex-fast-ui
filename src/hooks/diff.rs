use similar::{ChangeTag, TextDiff};

/// One line of a diff: sign, text, and tailwind color class
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub struct DiffLine {
    pub sign: char,
    pub text: String,
    pub class: &'static str,
}

/// Render a line-by-line colored diff between old and new text.
/// Returns a list of DiffLine entries (no HTML, just data; views apply classes).
#[allow(dead_code)]
pub fn render_colored_diff(old: &str, new: &str) -> Vec<DiffLine> {
    let diff = TextDiff::from_lines(old, new);
    let mut out = Vec::new();

    for change in diff.iter_all_changes() {
        let (sign, class) = match change.tag() {
            ChangeTag::Delete => ('-', "text-red-400"),
            ChangeTag::Insert => ('+', "text-green-400"),
            ChangeTag::Equal => (' ', "text-muted-foreground/60"),
        };

        let mut text = change.value().to_string();
        // Trim trailing newline so it does not double up in a <pre>
        if text.ends_with('\n') {
            text.pop();
        }

        out.push(DiffLine { sign, text, class });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_changes() {
        let lines = render_colored_diff("a\nb", "a\nb");
        let signs: String = lines.iter().map(|l| l.sign).collect();
        assert_eq!(signs, "  ");
    }

    #[test]
    fn test_insert_only() {
        let lines = render_colored_diff("", "new line\n");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].sign, '+');
        assert_eq!(lines[0].text, "new line");
    }

    #[test]
    fn test_delete_and_insert() {
        let lines = render_colored_diff("old\n", "new\n");
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].sign, '-');
        assert_eq!(lines[1].sign, '+');
    }

    #[test]
    fn test_mixed_context() {
        let lines = render_colored_diff("ctx1\nold\nctx2\n", "ctx1\nnew\nctx2\n");
        assert_eq!(lines.len(), 4);
        let signs: String = lines.iter().map(|l| l.sign).collect();
        assert_eq!(signs, " -+ ");
    }
}
