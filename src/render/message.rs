use dioxus::prelude::*;

/// User message bubble (right-aligned, ChatGPT-style).
#[component]
pub fn UserMessageView(text: String) -> Element {
    if text.trim().is_empty() {
        return rsx! {};
    }
    rsx! {
        article { class: "flex justify-end py-3 px-4",
            div { class: "max-w-[78%] rounded-lg bg-[#303030] px-4 py-3 text-[15px] leading-7 text-[#ececec]",
                "{text}"
            }
        }
    }
}

/// Agent/assistant message (left-aligned, markdown rendered).
#[component]
pub fn AgentMessageView(text: String, phase: Option<String>) -> Element {
    if text.trim().is_empty() {
        return rsx! {};
    }
    let html = render_markdown(&text);
    let phase_label = phase.as_deref().unwrap_or("");

    rsx! {
        article { class: "py-3 px-4",
            if !phase_label.is_empty() {
                div { class: "mb-2 text-xs text-[#8b8b8b] font-medium", "{phase_label}" }
            }
            div {
                class: "max-w-3xl text-[15px] leading-7 text-[#ececec] prose prose-invert",
                dangerous_inner_html: "{html}"
            }
        }
    }
}

/// Simple markdown-to-HTML renderer using comrak.
pub fn render_markdown(text: &str) -> String {
    use comrak::options::{Extension, Render, Parse};
    
    let mut extension = Extension::default();
    extension.strikethrough = true;
    extension.tagfilter = true;
    extension.table = true;
    extension.autolink = true;

    let mut render = Render::default();
    render.hardbreaks = true;
    render.github_pre_lang = true;

    let options = comrak::Options {
        extension,
        render,
        parse: Parse::default(),
    };

    comrak::markdown_to_html_with_plugins(text, &options, &comrak::options::Plugins::default())
}
