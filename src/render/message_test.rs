use super::{
    collapsed_user_prompt, render_markdown, should_collapse_user_prompt, user_message_attachments,
    AgentMessageView, UserMessageView,
};
use crate::types::UserInput;
use dioxus::prelude::*;

#[test]
fn fenced_code_is_syntax_highlighted() {
    let html = render_markdown("```rust\nfn main() {}\n```");

    assert!(html.contains("lang=\"rust\""));
    assert!(html.contains("<span style=\"color:"));
}

#[test]
fn fenced_code_renders_always_visible_copy_button() {
    let html = render_markdown("```rust\nfn main() {}\n```");

    assert!(html.contains(r#"class="cfu-code-wrap""#), "{html}");
    assert!(html.contains(r#"class="cfu-code-copy""#), "{html}");
    assert!(html.contains(r#"data-cfu-copy-kind="code""#), "{html}");
    assert!(html.contains(r#"aria-label="Copy code""#), "{html}");
    assert!(html.contains(r#"class="cfu-copy-check""#), "{html}");
}

#[test]
fn fallback_markdown_code_copy_shows_checkmark_for_two_seconds() {
    let script = include_str!("../../public/autoscroll.js");

    assert!(script.contains("class=\"cfu-copy-check\""), "{script}");
    assert!(script.contains("classList.add('is-copied')"), "{script}");
    assert!(script.contains("}, 2000);"), "{script}");
    assert!(!script.contains("}, 900);"), "{script}");
}

#[test]
fn code_copy_checkmark_hover_keeps_transparent_background() {
    let css = include_str!("../../public/tailwind.css");

    assert!(css.contains("--color-code: #2f2f2f;"), "{css}");
    assert!(
        css.contains(".cfu-code-copy:hover:not(.is-copied)"),
        "{css}"
    );
    assert!(css.contains(".cfu-code-copy.is-copied:hover"), "{css}");
}

#[test]
fn tables_render_hover_copy_button() {
    let html = render_markdown("| A | B |\n| - | - |\n| one | two |\n");

    assert!(html.contains(r#"class="cfu-table-copy-wrap""#), "{html}");
    assert!(html.contains(r#"class="cfu-table-copy""#), "{html}");
    assert!(html.contains(r#"data-cfu-copy-kind="table""#), "{html}");
    assert!(html.contains("Copy table"), "{html}");
}

#[test]
fn task_list_items_render_as_checkboxes() {
    let html = render_markdown("- [x] done\n- [ ] todo");

    assert!(html.contains("class=\"contains-task-list\""));
    assert!(html.contains("class=\"task-list-item\""));
    assert!(html.contains("class=\"task-list-item-checkbox\" checked=\"\" disabled=\"\""));
    assert!(html.contains("class=\"task-list-item-checkbox\" disabled=\"\""));
}

#[test]
fn agent_message_uses_tailwind_typography_classes() {
    let html = dioxus_ssr::render_element(dioxus::prelude::rsx! {
        AgentMessageView {
            text: "hello".to_string(),
            _phase: None::<String>,
        }
    });

    assert!(html.contains("prose"), "{html}");
    assert!(html.contains("cfu-prose"), "{html}");
    assert!(html.contains("markdown"), "{html}");
    assert!(!html.contains("markdown max-w-3xl"), "{html}");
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
fn user_message_bubble_uses_compact_vertical_padding() {
    let html = dioxus_ssr::render_element(dioxus::prelude::rsx! {
        UserMessageView {
            text: "hello".to_string(),
            content: vec![UserInput::Text {
                text: "hello".to_string(),
                text_elements: Vec::new(),
            }],
        }
    });

    assert!(html.contains("px-3 py-1.5"), "{html}");
    assert!(!html.contains("px-3 py-2"), "{html}");
}

#[test]
fn user_message_renders_copy_button_below_bubble() {
    let html = dioxus_ssr::render_element(dioxus::prelude::rsx! {
        UserMessageView {
            text: "hello".to_string(),
            content: vec![UserInput::Text {
                text: "hello".to_string(),
                text_elements: Vec::new(),
            }],
        }
    });

    assert!(
        html.contains(r#"data-testid="user-message-copy""#),
        "{html}"
    );
    assert!(html.contains("cfu-user-message-actions"), "{html}");
    let bubble_index = html
        .find(r#"data-testid="user-message-bubble""#)
        .expect("user bubble should render");
    let copy_index = html
        .find(r#"data-testid="user-message-copy""#)
        .expect("copy button should render");
    assert!(bubble_index < copy_index, "{html}");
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

#[test]
fn user_message_attachments_match_tui_image_only_inputs() {
    // Upstream TUI maps app-server user inputs to visible attachments for
    // Image/LocalImage only:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/user_messages.rs#L601-L640
    let attachments = user_message_attachments(&[
        UserInput::Text {
            text: "review this".to_string(),
            text_elements: Vec::new(),
        },
        UserInput::Image {
            url: "https://example.com/remote.png".to_string(),
            detail: None,
        },
        UserInput::LocalImage {
            path: "/workspace/local.png".to_string(),
            detail: None,
        },
        UserInput::Skill {
            name: "demo".to_string(),
            path: "/workspace/.codex/skills/demo/SKILL.md".to_string(),
        },
        UserInput::Mention {
            name: "repo".to_string(),
            path: "app://repo".to_string(),
        },
        UserInput::Other {
            kind: "file".to_string(),
            data: serde_json::json!({
                "type": "file",
                "path": "/workspace/Cargo.toml",
                "label": "Cargo.toml",
            }),
        },
    ]);

    assert_eq!(
        attachments
            .iter()
            .map(|attachment| attachment.label.as_str())
            .collect::<Vec<_>>(),
        vec!["remote.png", "local.png"]
    );
}

#[test]
fn user_message_renders_attachment_thumbs_above_bubble_without_remove_buttons() {
    let html = dioxus_ssr::render_element(dioxus::prelude::rsx! {
        UserMessageView {
            text: "review these".to_string(),
            content: vec![
                UserInput::Image {
                    url: "data:image/png;base64,first".to_string(),
                    detail: None,
                },
                UserInput::Image {
                    url: "https://example.com/second.webp".to_string(),
                    detail: None,
                },
                UserInput::Text {
                    text: "review these".to_string(),
                    text_elements: Vec::new(),
                },
            ],
        }
    });

    assert_eq!(
        html.match_indices(r#"data-testid="attachment-thumb""#)
            .count(),
        2,
        "{html}"
    );
    assert_eq!(
        html.match_indices(r#"data-testid="attachment-remove""#)
            .count(),
        0,
        "{html}"
    );
    assert!(html.contains(r#"data-testid="user-attachments""#), "{html}");
    assert!(
        html.contains(r#"data-testid="user-message-bubble""#),
        "{html}"
    );
    let attachments_index = html
        .find(r#"data-testid="user-attachments""#)
        .expect("user attachments should render");
    let bubble_index = html
        .find(r#"data-testid="user-message-bubble""#)
        .expect("user bubble should render");
    assert!(attachments_index < bubble_index, "{html}");
}
