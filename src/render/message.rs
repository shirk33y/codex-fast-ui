use dioxus::prelude::*;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::types::HookPromptFragment;

static MARKDOWN_CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
static SYNTAX_HIGHLIGHTER: OnceLock<comrak::plugins::syntect::SyntectAdapter> = OnceLock::new();

/// User message bubble (right-aligned, ChatGPT-style).
#[component]
pub fn UserMessageView(text: String) -> Element {
    if text.trim().is_empty() {
        return rsx! {};
    }
    rsx! {
        article { class: "flex justify-end py-1.5 px-4", "data-role": "user",
            div { class: "max-w-[78%] rounded-md bg-panel-soft px-3 py-1.5 text-[14px] leading-6 text-ink",
                "{text}"
            }
        }
    }
}

#[component]
pub fn HookPromptView(fragments: Vec<HookPromptFragment>) -> Element {
    let text = fragments
        .iter()
        .map(|fragment| fragment.text.trim())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    if text.is_empty() {
        return rsx! {};
    }

    rsx! {
        article { class: "py-1.5 px-4",
            div { class: "max-w-3xl rounded-md border border-line-soft bg-panel/45 px-3 py-2 text-[13px] leading-5 text-muted",
                pre { class: "whitespace-pre-wrap font-mono", "{text}" }
            }
        }
    }
}

/// Agent/assistant message (left-aligned, markdown rendered).
#[component]
pub fn AgentMessageView(text: String, _phase: Option<String>) -> Element {
    if text.trim().is_empty() {
        return rsx! {};
    }
    let html = render_markdown_cached(&text);

    rsx! {
        article { class: "py-1.5 px-4",
            div {
                class: "markdown max-w-3xl text-[14px] leading-6 text-ink",
                dangerous_inner_html: "{html}"
            }
        }
    }
}

/// Simple markdown-to-HTML renderer using comrak.
pub fn render_markdown(text: &str) -> String {
    use comrak::options::{Extension, Parse, Render};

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

    let syntax_highlighter = SYNTAX_HIGHLIGHTER
        .get_or_init(|| comrak::plugins::syntect::SyntectAdapter::new(Some("base16-ocean.dark")));
    let mut plugins = comrak::options::Plugins::default();
    plugins.render.codefence_syntax_highlighter = Some(syntax_highlighter);

    comrak::markdown_to_html_with_plugins(text, &options, &plugins)
}

pub fn render_markdown_cached(text: &str) -> String {
    let cache = MARKDOWN_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(html) = cache.lock().ok().and_then(|guard| guard.get(text).cloned()) {
        return html;
    }

    let html = render_markdown(text);
    if let Ok(mut guard) = cache.lock() {
        guard.insert(text.to_string(), html.clone());
    }
    html
}

#[cfg(test)]
pub(crate) fn clear_markdown_cache_for_tests() {
    if let Some(cache) = MARKDOWN_CACHE.get() {
        if let Ok(mut guard) = cache.lock() {
            guard.clear();
        }
    }
}

#[cfg(test)]
#[path = "message_test.rs"]
mod message_test;
