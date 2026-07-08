use dioxus::prelude::*;

/// Thinking/reasoning block (collapsible, ChatGPT-style).
#[component]
pub fn ReasoningView(summary: Vec<String>, content: Vec<String>) -> Element {
    let display_text = reasoning_display_text(&summary, &content);

    if display_text.trim().is_empty() {
        return rsx! {};
    }

    let html = crate::render::message::render_markdown_cached(&display_text);
    let label = reasoning_label(&summary);
    let content_class = format!(
        "mt-2 border-l border-line pl-3 text-faint {}",
        crate::render::message::MARKDOWN_CLASS
    );

    rsx! {
        article { class: "py-2 px-4",
            details { class: "group",
                summary { class: "flex cursor-pointer items-center gap-2 text-sm text-muted hover:text-ink transition-colors rounded px-2 py-1 -ml-2",
                    svg {
                        class: "size-4 transition-transform group-open:rotate-90",
                        view_box: "0 0 20 20",
                        fill: "currentColor",
                        path { d: "M7.529 3.779a.625.625 0 01.942 0l5.75 5.75a.625.625 0 010 .942l-5.75 5.75a.625.625 0 01-.942-.942L12.808 10 7.529 4.72a.625.625 0 010-.942z" }
                    }
                    span { "{label}" }
                }
                crate::render::message::MarkdownHtmlView {
                    html,
                    class: content_class,
                }
            }
        }
    }
}

pub(crate) fn reasoning_display_text(summary: &[String], content: &[String]) -> String {
    let content_text = content
        .iter()
        .map(String::as_str)
        .filter(|text| !text.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    if !content_text.trim().is_empty() {
        return content_text;
    }
    summary
        .iter()
        .map(String::as_str)
        .filter(|text| !text.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub(crate) fn reasoning_label(summary: &[String]) -> String {
    summary
        .iter()
        .map(|text| text.trim())
        .find(|text| !text.is_empty())
        .map(reasoning_header_label)
        .filter(|label| !label.trim().is_empty())
        .unwrap_or_else(|| "Thinking".to_string())
}

fn reasoning_header_label(text: &str) -> String {
    let text = text.trim();
    if let Some(stripped) = text.strip_prefix("**").and_then(|rest| {
        let end = rest.find("**")?;
        Some(&rest[..end])
    }) {
        return stripped.trim().to_string();
    }
    text.lines().next().unwrap_or("Thinking").trim().to_string()
}

/// Plan item (collapsible, similar styling).
#[component]
pub fn PlanView(text: String) -> Element {
    if text.trim().is_empty() {
        return rsx! {};
    }
    let html = crate::render::message::render_markdown(&text);
    let content_class = format!(
        "mt-2 border-l border-line pl-3 text-faint {}",
        crate::render::message::MARKDOWN_CLASS
    );

    rsx! {
        article { class: "py-2 px-4",
            details { class: "group",
                summary { class: "flex cursor-pointer items-center gap-2 text-sm text-muted hover:text-ink transition-colors rounded px-2 py-1 -ml-2",
                    svg {
                        class: "size-4 transition-transform group-open:rotate-90",
                        view_box: "0 0 20 20",
                        fill: "currentColor",
                        path { d: "M7.529 3.779a.625.625 0 01.942 0l5.75 5.75a.625.625 0 010 .942l-5.75 5.75a.625.625 0 01-.942-.942L12.808 10 7.529 4.72a.625.625 0 010-.942z" }
                    }
                    span { "Plan" }
                }
                crate::render::message::MarkdownHtmlView {
                    html,
                    class: content_class,
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "reasoning_test.rs"]
mod reasoning_test;
