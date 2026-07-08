use super::{reasoning_display_text, reasoning_label};

#[test]
fn reasoning_display_prefers_content_over_summary() {
    let summary = vec!["**Plan**\n\nShort summary".to_string()];
    let content = vec!["Step one".to_string(), "Step two".to_string()];

    assert_eq!(
        reasoning_display_text(&summary, &content),
        "Step one\n\nStep two"
    );
}

#[test]
fn reasoning_display_falls_back_to_summary() {
    let summary = vec!["High level reasoning".to_string()];
    let content = vec!["  ".to_string()];

    assert_eq!(
        reasoning_display_text(&summary, &content),
        "High level reasoning"
    );
}

#[test]
fn reasoning_label_matches_tui_header_fallbacks() {
    assert_eq!(
        reasoning_label(&["**High level plan**\n\nDetails".to_string()]),
        "High level plan"
    );
    assert_eq!(
        reasoning_label(&["Detailed reasoning goes here.".to_string()]),
        "Detailed reasoning goes here."
    );
    assert_eq!(reasoning_label(&[]), "Thinking");
}

#[test]
fn reasoning_status_defaults_to_thinking_for_raw_content_only() {
    let summary = Vec::new();
    let content = vec!["The user says: \"hello\".".to_string()];

    assert_eq!(reasoning_label(&summary), "Thinking");
    assert_eq!(
        reasoning_display_text(&summary, &content),
        "The user says: \"hello\"."
    );
}
