use dioxus::prelude::*;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::types::{HookPromptFragment, UserInput};

static MARKDOWN_CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
static SYNTAX_HIGHLIGHTER: OnceLock<comrak::plugins::syntect::SyntectAdapter> = OnceLock::new();
const USER_PROMPT_COLLAPSE_CHARS: usize = 900;
const USER_PROMPT_COLLAPSE_LINES: usize = 14;

/// User message bubble (right-aligned, ChatGPT-style).
#[component]
pub fn UserMessageView(text: String, content: Vec<UserInput>) -> Element {
    let attachments = user_message_attachments(&content);
    if text.trim().is_empty() && attachments.is_empty() {
        return rsx! {};
    }
    let mut expanded = use_signal(|| false);
    let collapsible = should_collapse_user_prompt(&text);
    let display_text = if collapsible && !expanded() {
        collapsed_user_prompt(&text)
    } else {
        text.clone()
    };

    rsx! {
        article { class: "flex justify-end py-1.5 px-4", "data-role": "user", "data-testid": "user-message",
            div { class: "flex max-w-[78%] flex-col items-end gap-2",
                if !attachments.is_empty() {
                    div { class: "flex max-w-full flex-wrap justify-end gap-2", "data-testid": "user-attachments",
                        for attachment in attachments {
                            UserAttachmentThumb { attachment }
                        }
                    }
                }
                if !text.trim().is_empty() {
                    div { class: "rounded-lg bg-panel-soft px-3 py-2 text-[14px] leading-6 text-ink", "data-testid": "user-message-bubble",
                        div { class: "whitespace-pre-wrap break-words", "{display_text}" }
                        if collapsible {
                            button {
                                class: "mt-1 inline-flex items-center gap-1 text-sm text-muted hover:text-ink",
                                type: "button",
                                "data-testid": "user-message-toggle",
                                onclick: move |_| {
                                    let next = !expanded();
                                    expanded.set(next);
                                },
                                if expanded() {
                                    "Show less"
                                } else {
                                    "Show more"
                                }
                                svg {
                                    class: if expanded() { "size-3 rotate-180" } else { "size-3" },
                                    view_box: "0 0 20 20",
                                    fill: "currentColor",
                                    path { d: "M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserAttachment {
    pub label: String,
    pub source: Option<String>,
}

#[component]
fn UserAttachmentThumb(attachment: UserAttachment) -> Element {
    rsx! {
        div {
            class: "relative flex h-20 w-20 items-center justify-center overflow-hidden rounded-lg border border-line-soft bg-panel text-[11px] leading-4 text-muted",
            title: "{attachment.label}",
            "data-testid": "user-attachment",
            if let Some(source) = attachment.source {
                img {
                    class: "h-full w-full object-cover",
                    src: "{source}",
                    alt: "{attachment.label}",
                    loading: "lazy",
                }
            } else {
                div { class: "flex h-full w-full flex-col items-center justify-center gap-1 px-1 text-center",
                    div {
                        class: "flex size-8 items-center justify-center rounded-md bg-panel-soft text-faint",
                        "data-testid": "user-attachment-icon",
                        svg {
                            class: "size-5",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "1.8",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            path { d: "M4 5.5A2.5 2.5 0 0 1 6.5 3h11A2.5 2.5 0 0 1 20 5.5v13a2.5 2.5 0 0 1-2.5 2.5h-11A2.5 2.5 0 0 1 4 18.5v-13Z" }
                            path { d: "m7 16 3.2-3.2a1.1 1.1 0 0 1 1.55 0L14 15l1.25-1.25a1.1 1.1 0 0 1 1.55 0L19 16" }
                            path { d: "M8.5 8.5h.01" }
                        }
                    }
                    span {
                        class: "line-clamp-2 w-full break-words px-1",
                        "data-testid": "user-attachment-label",
                        "{attachment.label}"
                    }
                }
            }
        }
    }
}

pub fn user_message_attachments(content: &[UserInput]) -> Vec<UserAttachment> {
    content
        .iter()
        .filter_map(|input| match input {
            UserInput::Image { url, .. } => Some(UserAttachment {
                label: attachment_label(url),
                source: non_empty_image_source(url),
            }),
            UserInput::LocalImage { path, .. } => Some(UserAttachment {
                label: attachment_label(path),
                source: non_empty_image_source(path),
            }),
            _ => None,
        })
        .collect()
}

fn non_empty_image_source(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else if value.starts_with("data:")
        || value.starts_with("http://")
        || value.starts_with("https://")
    {
        Some(value.to_string())
    } else {
        None
    }
}

fn attachment_label(value: &str) -> String {
    let value = value.trim();
    if value.starts_with("data:") {
        return "image".to_string();
    }
    value
        .rsplit(['/', '\\'])
        .next()
        .filter(|label| !label.is_empty())
        .unwrap_or("image")
        .to_string()
}

pub fn should_collapse_user_prompt(text: &str) -> bool {
    text.chars().count() > USER_PROMPT_COLLAPSE_CHARS
        || text.lines().count() > USER_PROMPT_COLLAPSE_LINES
}

pub fn collapsed_user_prompt(text: &str) -> String {
    let mut output = String::new();
    let mut chars = 0;
    for (line_index, line) in text.lines().enumerate() {
        if line_index >= USER_PROMPT_COLLAPSE_LINES || chars >= USER_PROMPT_COLLAPSE_CHARS {
            break;
        }
        if line_index > 0 {
            output.push('\n');
            chars += 1;
        }
        let remaining = USER_PROMPT_COLLAPSE_CHARS.saturating_sub(chars);
        if line.chars().count() > remaining {
            output.extend(line.chars().take(remaining));
            break;
        }
        output.push_str(line);
        chars += line.chars().count();
    }
    output.trim_end().to_string()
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

    let extension = Extension {
        strikethrough: true,
        tagfilter: true,
        table: true,
        autolink: true,
        ..Default::default()
    };

    let render = Render {
        hardbreaks: true,
        github_pre_lang: true,
        ..Default::default()
    };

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
