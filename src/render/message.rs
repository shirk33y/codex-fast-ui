use dioxus::prelude::*;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::components::attachments::{
    attachment_label, non_empty_image_source, AttachmentGallery, AttachmentPreview, AttachmentThumb,
};
use crate::types::{HookPromptFragment, UserInput};

static MARKDOWN_CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
static SYNTAX_HIGHLIGHTER: OnceLock<comrak::plugins::syntect::SyntectAdapter> = OnceLock::new();
pub(crate) const MARKDOWN_CLASS: &str =
    "markdown prose prose-neutral prose-invert prose-sm cfu-prose max-w-3xl text-[14px] leading-[22px]";
const HOOK_PROMPT_MARKDOWN_CLASS: &str =
    "markdown prose prose-neutral prose-invert prose-sm cfu-prose max-w-none text-[13px] leading-5 text-muted";
const USER_PROMPT_COLLAPSE_CHARS: usize = 900;
const USER_PROMPT_COLLAPSE_LINES: usize = 14;
const SYNTAX_HIGHLIGHT_MAX_CODE_LINES: usize = 16;

/// User message bubble (right-aligned, ChatGPT-style).
#[component]
pub fn UserMessageView(text: String, content: Vec<UserInput>) -> Element {
    let attachments = user_message_attachments(&content);
    if text.trim().is_empty() && attachments.is_empty() {
        return rsx! {};
    }
    let mut expanded = use_signal(|| false);
    let mut preview_attachment = use_signal(|| None::<AttachmentPreview>);
    let collapsible = should_collapse_user_prompt(&text);
    let display_text = if collapsible && !expanded() {
        collapsed_user_prompt(&text)
    } else {
        text.clone()
    };
    let copy_text = text.clone();
    let mut copied = use_signal(|| false);

    rsx! {
        article { class: "flex w-full min-w-0 justify-end py-1.5 px-4", "data-role": "user", "data-testid": "user-message",
            div { class: "cfu-user-message-shell flex min-w-0 max-w-[78%] flex-col items-end gap-2",
                if !attachments.is_empty() {
                    div { class: "flex max-w-full flex-wrap justify-end gap-2", "data-testid": "user-attachments",
                        for (attachment_index, attachment) in attachments.into_iter().enumerate() {
                            UserMessageAttachmentThumb {
                                key: "{attachment_key(&attachment, attachment_index)}",
                                attachment,
                                on_preview: move |attachment| preview_attachment.set(Some(attachment)),
                            }
                        }
                    }
                }
                if !text.trim().is_empty() {
                    div { class: "flex min-w-0 max-w-full flex-col items-end",
                        div { class: "min-w-0 max-w-full rounded-2xl bg-user-bubble px-3 py-1.5 text-[14px] leading-6 text-ink", "data-testid": "user-message-bubble",
                            div { class: "cfu-user-message-text whitespace-pre-wrap", "{display_text}" }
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
                        div { class: "cfu-user-message-actions",
                            button {
                                class: if copied() { "cfu-message-copy is-copied" } else { "cfu-message-copy" },
                                type: "button",
                                title: if copied() { "Copied" } else { "Copy" },
                                "aria-label": if copied() { "Copied" } else { "Copy message" },
                                "data-testid": "user-message-copy",
                                onclick: move |_| {
                                    crate::platform::copy_text(copy_text.clone());
                                    copied.set(true);
                                    spawn(async move {
                                        copy_checkmark_delay().await;
                                        copied.set(false);
                                    });
                                },
                                CopyGlyph { copied: copied() }
                            }
                        }
                    }
                }
            }
            if let Some(attachment) = preview_attachment.read().clone() {
                AttachmentGallery {
                    attachment,
                    on_close: move |_| preview_attachment.set(None),
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserMessageAttachment {
    pub preview: AttachmentPreview,
    pub local_path: Option<String>,
}

#[component]
fn UserMessageAttachmentThumb(
    attachment: UserMessageAttachment,
    on_preview: EventHandler<AttachmentPreview>,
) -> Element {
    let local_path = attachment.local_path.clone();
    let local_image = use_resource(move || {
        let local_path = local_path.clone();
        async move {
            match local_path {
                Some(path) => crate::app_server::load_local_image(path)
                    .await
                    .ok()
                    .flatten(),
                None => None,
            }
        }
    });
    let mut preview = attachment.preview;
    if preview.source.is_none() {
        preview.source = local_image.read().clone().flatten();
    }

    rsx! {
        AttachmentThumb {
            attachment: preview,
            on_remove: None,
            on_preview,
        }
    }
}

fn attachment_key(attachment: &UserMessageAttachment, index: usize) -> String {
    let source = attachment.preview.source.as_deref().unwrap_or_default();
    let local_path = attachment.local_path.as_deref().unwrap_or_default();
    format!(
        "attachment:{index}:{}:{source}:{local_path}",
        attachment.preview.label
    )
}

#[component]
fn CopyGlyph(copied: bool) -> Element {
    if copied {
        rsx! {
            svg {
                class: "cfu-copy-check",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                path { d: "M20 6 9 17l-5-5" }
            }
        }
    } else {
        rsx! {
            svg {
                class: "cfu-copy-icon",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                rect { x: "9", y: "9", width: "13", height: "13", rx: "2", ry: "2" }
                path { d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" }
            }
        }
    }
}

pub fn user_message_attachments(content: &[UserInput]) -> Vec<UserMessageAttachment> {
    content
        .iter()
        .filter_map(|input| match input {
            UserInput::Image { url, .. } => Some(UserMessageAttachment {
                preview: AttachmentPreview {
                    label: attachment_label(url),
                    source: non_empty_image_source(url),
                },
                local_path: None,
            }),
            UserInput::LocalImage { path, .. } => Some(UserMessageAttachment {
                preview: AttachmentPreview {
                    label: attachment_label(path),
                    source: non_empty_image_source(path),
                },
                local_path: Some(path.clone()),
            }),
            _ => None,
        })
        .collect()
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
    let html = render_markdown_cached(&text);

    rsx! {
        article { class: "py-1.5 px-4",
            div { class: "max-w-3xl rounded-md border border-line-soft bg-panel/45 px-3 py-2 text-[13px] leading-5 text-muted",
                MarkdownHtmlView {
                    html,
                    class: HOOK_PROMPT_MARKDOWN_CLASS.to_string(),
                }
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
            MarkdownHtmlView {
                html,
                class: MARKDOWN_CLASS.to_string(),
            }
        }
    }
}

#[component]
pub fn MarkdownHtmlView(html: String, class: String) -> Element {
    use_markdown_copy_handler();

    rsx! {
        div {
            class,
            dangerous_inner_html: "{html}"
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
        tasklist: true,
        ..Default::default()
    };

    let render = Render {
        hardbreaks: true,
        github_pre_lang: true,
        tasklist_classes: true,
        ..Default::default()
    };

    let options = comrak::Options {
        extension,
        render,
        parse: Parse::default(),
    };

    let mut plugins = comrak::options::Plugins::default();
    if syntax_highlighting_is_worthwhile(text) {
        let syntax_highlighter = SYNTAX_HIGHLIGHTER.get_or_init(|| {
            comrak::plugins::syntect::SyntectAdapter::new(Some("base16-ocean.dark"))
        });
        plugins.render.codefence_syntax_highlighter = Some(syntax_highlighter);
    }

    let html = comrak::markdown_to_html_with_plugins(text, &options, &plugins);
    enhance_markdown_html(&html)
}

fn syntax_highlighting_is_worthwhile(text: &str) -> bool {
    let mut code_lines = 0;
    let mut in_code_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code_fence = !in_code_fence;
            continue;
        }
        if in_code_fence {
            code_lines += 1;
            if code_lines > SYNTAX_HIGHLIGHT_MAX_CODE_LINES {
                return false;
            }
        }
    }
    true
}

fn enhance_markdown_html(html: &str) -> String {
    enhance_tables(&enhance_code_blocks(html))
}

fn enhance_code_blocks(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut cursor = 0;
    while let Some(relative_start) = html[cursor..].find("<pre") {
        let start = cursor + relative_start;
        let Some(pre_tag_end) = html[start..].find('>').map(|offset| start + offset) else {
            break;
        };
        let code_start = pre_tag_end + 1;
        if !html[code_start..].starts_with("<code") {
            output.push_str(&html[cursor..=pre_tag_end]);
            cursor = code_start;
            continue;
        }
        let Some(relative_end) = html[code_start..].find("</code></pre>") else {
            break;
        };
        let end = code_start + relative_end + "</code></pre>".len();
        output.push_str(&html[cursor..start]);
        output.push_str(r#"<div class="cfu-code-wrap">"#);
        if let Some(language) = extract_attr_value(&html[start..=pre_tag_end], "lang") {
            output.push_str(r#"<span class="cfu-code-language">"#);
            output.push_str(&escape_html_text(&language));
            output.push_str("</span>");
        }
        output.push_str(CODE_COPY_BUTTON_HTML);
        output.push_str(&html[start..end]);
        output.push_str("</div>");
        cursor = end;
    }
    output.push_str(&html[cursor..]);
    output
}

fn enhance_tables(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut cursor = 0;
    while let Some(relative_start) = html[cursor..].find("<table") {
        let start = cursor + relative_start;
        let Some(relative_end) = html[start..].find("</table>") else {
            break;
        };
        let end = start + relative_end + "</table>".len();
        output.push_str(&html[cursor..start]);
        output.push_str(r#"<div class="cfu-table-copy-wrap">"#);
        output.push_str(TABLE_COPY_BUTTON_HTML);
        output.push_str(&html[start..end]);
        output.push_str("</div>");
        cursor = end;
    }
    output.push_str(&html[cursor..]);
    output
}

const CODE_COPY_BUTTON_HTML: &str = r#"<button class="cfu-code-copy" type="button" aria-label="Copy code" title="Copy" data-cfu-copy-kind="code"><svg class="cfu-copy-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path></svg><svg class="cfu-copy-check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"></path></svg></button>"#;

const TABLE_COPY_BUTTON_HTML: &str = r#"<button class="cfu-table-copy" type="button" aria-label="Copy table" title="Copy table" data-cfu-copy-kind="table"><span class="cfu-copy-label">Copy table</span><svg class="cfu-copy-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path></svg><svg class="cfu-copy-check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"></path></svg></button>"#;

fn extract_attr_value(tag: &str, name: &str) -> Option<String> {
    let needle = format!(r#"{name}=""#);
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

fn escape_html_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(target_arch = "wasm32")]
fn use_markdown_copy_handler() {
    use_effect(move || {
        let _ = dioxus::document::eval(
            "if (!window.__cfuMarkdownCopyHandlerInstalled) {
                window.__cfuMarkdownCopyHandlerInstalled = true;
                const copiedTimers = new WeakMap();
                const tableText = table => Array.from(table.rows || [])
                    .map(row => Array.from(row.cells || [])
                        .map(cell => (cell.innerText || '').trim())
                        .join('\\t'))
                    .join('\\n');
                const copyText = async text => {
                    try {
                        if (navigator.clipboard?.writeText) {
                            await navigator.clipboard.writeText(text);
                            return true;
                        }
                    } catch (error) {
                        console.warn('clipboard api copy failed', error);
                    }
                    const textarea = document.createElement('textarea');
                    textarea.value = text;
                    textarea.setAttribute('readonly', '');
                    textarea.style.position = 'fixed';
                    textarea.style.left = '-9999px';
                    textarea.style.top = '0';
                    document.body.appendChild(textarea);
                    textarea.select();
                    try {
                        return document.execCommand('copy');
                    } catch (error) {
                        console.warn('clipboard fallback copy failed', error);
                        return false;
                    } finally {
                        textarea.remove();
                    }
                };
                const setCopied = button => {
                    button.classList.add('is-copied');
                    button.setAttribute('aria-label', 'Copied');
                    button.setAttribute('title', 'Copied');
                    const previousTimer = copiedTimers.get(button);
                    if (previousTimer) clearTimeout(previousTimer);
                    copiedTimers.set(button, setTimeout(() => {
                        button.classList.remove('is-copied');
                        const label = button.dataset.cfuCopyKind === 'table' ? 'Copy table' : 'Copy code';
                        button.setAttribute('aria-label', label);
                        button.setAttribute('title', button.dataset.cfuCopyKind === 'table' ? 'Copy table' : 'Copy');
                    }, 2000));
                };
                document.addEventListener('click', async event => {
                    const button = event.target?.closest?.('[data-cfu-copy-kind]');
                    if (!button) return;
                    const kind = button.dataset.cfuCopyKind;
                    let text = '';
                    if (kind === 'code') {
                        text = button.closest('.cfu-code-wrap')?.querySelector('pre code')?.innerText || '';
                    } else if (kind === 'table') {
                        const table = button.closest('.cfu-table-copy-wrap')?.querySelector('table');
                        text = table ? tableText(table) : '';
                    }
                    if (!text.trim()) return;
                    event.preventDefault();
                    event.stopPropagation();
                    setCopied(button);
                    void copyText(text);
                }, true);
            }",
        );
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn use_markdown_copy_handler() {}

#[cfg(target_arch = "wasm32")]
async fn copy_checkmark_delay() {
    gloo_timers::future::TimeoutFuture::new(2_000).await;
}

#[cfg(not(target_arch = "wasm32"))]
async fn copy_checkmark_delay() {
    tokio::time::sleep(std::time::Duration::from_millis(2_000)).await;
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
