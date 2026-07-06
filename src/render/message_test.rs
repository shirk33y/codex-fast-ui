use super::{
    collapsed_user_prompt, render_markdown, should_collapse_user_prompt, user_message_attachments,
};
use crate::types::UserInput;

#[test]
fn fenced_code_is_syntax_highlighted() {
    let html = render_markdown("```rust\nfn main() {}\n```");

    assert!(html.contains("lang=\"rust\""));
    assert!(html.contains("<span style=\"color:"));
}

#[test]
fn long_user_prompt_is_collapsed_before_rendering() {
    let prompt = (0..20)
        .map(|idx| format!("line {idx}"))
        .collect::<Vec<_>>()
        .join("\n");

    assert!(should_collapse_user_prompt(&prompt));
    assert_eq!(collapsed_user_prompt(&prompt).lines().count(), 14);
    assert!(!collapsed_user_prompt(&prompt).contains("line 14"));
}

#[test]
fn short_user_prompt_stays_expanded() {
    let prompt = "short prompt\nwith two lines";

    assert!(!should_collapse_user_prompt(prompt));
    assert_eq!(collapsed_user_prompt(prompt), prompt);
}

#[test]
fn user_message_attachments_extract_browser_renderable_images() {
    let attachments = user_message_attachments(&[
        UserInput::Text {
            text: "hello".to_string(),
            text_elements: Vec::new(),
        },
        UserInput::Image {
            url: "https://example.com/a.png".to_string(),
            detail: None,
        },
        UserInput::Image {
            url: "data:image/png;base64,abc".to_string(),
            detail: None,
        },
        UserInput::LocalImage {
            path: "/workspace/b.png".to_string(),
            detail: None,
        },
    ]);

    assert_eq!(attachments.len(), 3);
    assert_eq!(attachments[0].label, "a.png");
    assert_eq!(
        attachments[0].source.as_deref(),
        Some("https://example.com/a.png")
    );
    assert_eq!(attachments[1].label, "image");
    assert_eq!(
        attachments[1].source.as_deref(),
        Some("data:image/png;base64,abc")
    );
    assert_eq!(attachments[2].label, "b.png");
    assert_eq!(attachments[2].source, None);
}
