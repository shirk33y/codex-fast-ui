use dioxus_native::prelude::*;

/// Thinking/reasoning block (collapsible, ChatGPT-style).
#[component]
pub fn ReasoningView(summary: Vec<String>, content: Vec<String>) -> Element {
    let _ = (summary, content);
    return rsx! {};
}

#[component]
pub fn ReasoningViewDebug(summary: Vec<String>, content: Vec<String>) -> Element {
    let summary_text = summary.join("\n");
    let content_text = content.join("\n\n");
    let display_text = if content_text.trim().is_empty() {
        summary_text
    } else {
        content_text
    };

    if display_text.trim().is_empty() {
        return rsx! {};
    }

    let html = crate::render::message::render_markdown(&display_text);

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
                    span { "Thinking" }
                }
                div { class: "mt-2 border-l border-line pl-3 text-[15px] leading-7 text-faint prose",
                    dangerous_inner_html: "{html}"
                }
            }
        }
    }
}

/// Plan item (collapsible, similar styling).
#[component]
pub fn PlanView(text: String) -> Element {
    if text.trim().is_empty() {
        return rsx! {};
    }
    let html = crate::render::message::render_markdown(&text);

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
                div { class: "mt-2 border-l border-line pl-3 text-[15px] leading-7 text-faint prose",
                    dangerous_inner_html: "{html}"
                }
            }
        }
    }
}
