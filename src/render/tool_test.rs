use super::{tool_class1_row_class, tool_code_body_class, tool_terminal_body_class};

#[test]
fn class1_row_is_borderless_and_backgroundless() {
    let class = tool_class1_row_class();

    assert!(!class.contains("border"));
    assert!(!class.contains("bg-"));
    assert!(class.contains("text-muted"));
}

#[test]
fn terminal_body_uses_dark_monospace_container() {
    let class = tool_terminal_body_class();

    assert!(class.contains("rounded"));
    assert!(class.contains("border"));
    assert!(class.contains("bg-code"));
    assert!(class.contains("font-mono"));
}

#[test]
fn code_body_uses_lighter_monospace_container() {
    let class = tool_code_body_class();

    assert!(class.contains("rounded"));
    assert!(class.contains("border"));
    assert!(class.contains("bg-surface"));
    assert!(class.contains("font-mono"));
}
