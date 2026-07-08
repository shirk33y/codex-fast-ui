use crate::types::FileChangeEntry;
use dioxus::prelude::*;

#[component]
pub fn StatusDivider(label: String) -> Element {
    let label = status_divider_display_label(&label);
    rsx! {
        div {
            class: status_divider_class(),
            "data-testid": "status-divider",
            div { class: status_divider_line_class() }
            div { class: status_divider_label_class(),
                span { "{label}" }
            }
            div { class: status_divider_line_class() }
        }
    }
}

#[component]
pub fn StatusLine(label: String) -> Element {
    rsx! {
        div {
            class: status_line_class(),
            "data-testid": "status-line",
            "{label}"
        }
    }
}

pub(crate) fn status_divider_class() -> &'static str {
    "my-5 flex w-full items-center gap-3 text-[14px] leading-6 text-muted"
}

pub(crate) fn status_line_class() -> &'static str {
    "border-b border-line-soft px-4 pb-2 pt-0.5 text-[14px] leading-6 text-muted"
}

pub(crate) fn status_divider_line_class() -> &'static str {
    "flex-1 border-t border-line"
}

pub(crate) fn status_divider_label_class() -> &'static str {
    "flex shrink-0 items-center gap-1 whitespace-nowrap"
}

pub(crate) fn status_divider_display_label(label: &str) -> String {
    strip_status_prefix(label).trim().to_string()
}

/// File change / patch applied indicator.
#[component]
pub fn FileChangeView(status: String, entries: Vec<FileChangeEntry>) -> Element {
    rsx! {
        article { class: "py-2 px-4 space-y-2",
            div { class: "flex items-center gap-2 text-sm text-muted",
                IconFile { }
                span { "{status}" }
            }
            for (entry_index, entry) in entries.into_iter().enumerate() {
                FileChangeEntryView {
                    key: "{file_change_entry_key(&entry, entry_index)}",
                    entry,
                }
            }
        }
    }
}

#[component]
fn FileChangeEntryView(entry: FileChangeEntry) -> Element {
    rsx! {
        FileResourceCard { entry: entry.clone() }
        FileDiffCard { entry }
    }
}

fn file_change_entry_key(entry: &FileChangeEntry, index: usize) -> String {
    format!("file-change:{index}:{}:{}", entry.change_type, entry.path)
}

#[component]
fn FileResourceCard(entry: FileChangeEntry) -> Element {
    let name = file_name(&entry.path);
    let meta = file_resource_meta(&entry.path);
    rsx! {
        div { class: "flex items-center justify-between rounded border border-line bg-panel px-3 py-2 text-sm text-ink",
            div { class: "flex min-w-0 items-center gap-2",
                IconFile { }
                div { class: "min-w-0",
                    div { class: "truncate font-medium", "{name}" }
                    div { class: "text-xs text-muted", "{meta}" }
                }
            }
            div { class: "text-xs text-muted", "Open" }
        }
    }
}

#[component]
fn FileDiffCard(entry: FileChangeEntry) -> Element {
    let name = file_name(&entry.path);
    let action = file_change_action_label(&entry.change_type);
    let diff = file_change_diff_details(&entry);
    rsx! {
        div { class: "rounded border border-line bg-panel text-sm text-ink",
            div { class: "flex items-center justify-between px-3 py-2",
                div { class: "flex min-w-0 items-center gap-2",
                    IconFile { }
                    span { class: "truncate", "{action} {name}" }
                    span { class: "text-good", "+{entry.additions}" }
                    if entry.deletions > 0 {
                        span { class: "text-bad", "-{entry.deletions}" }
                    } else {
                        span { class: "text-bad", "-0" }
                    }
                }
                div { class: "flex items-center gap-4 text-xs text-muted",
                    span { "Undo" }
                    span { "Review" }
                }
            }
            div { class: "border-t border-line px-3 py-1 text-xs text-muted", "Details" }
            if let Some(diff) = diff {
                pre {
                    class: "overflow-x-auto border-t border-line bg-surface px-3 py-2 text-xs leading-5 text-ink",
                    "data-testid": "file-change-diff-body",
                    "{diff}"
                }
            }
        }
    }
}

#[component]
fn IconFile() -> Element {
    rsx! {
        svg {
            class: "size-4 shrink-0 text-muted",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            path { d: "M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z" }
            polyline { points: "14 2 14 8 20 8" }
        }
    }
}

fn file_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

fn file_resource_meta(path: &str) -> String {
    let extension = file_name(path)
        .rsplit_once('.')
        .map(|(_, extension)| extension.trim())
        .filter(|extension| !extension.is_empty())
        .map(str::to_ascii_uppercase)
        .unwrap_or_else(|| "FILE".to_string());
    format!("Document · {extension}")
}

fn file_change_action_label(change_type: &str) -> &'static str {
    match change_type.trim().to_ascii_lowercase().as_str() {
        "add" | "create" | "created" => "Created",
        "delete" | "remove" | "removed" | "deleted" => "Deleted",
        _ => "Edited",
    }
}

pub(crate) fn file_change_diff_details(entry: &FileChangeEntry) -> Option<String> {
    entry
        .diff
        .as_deref()
        .map(str::trim)
        .filter(|diff| !diff.is_empty())
        .map(String::from)
}

/// Context compaction notice.
#[component]
pub fn ContextCompactionView() -> Element {
    rsx! {
        StatusDivider {
            label: "Context automatically compacted".to_string(),
        }
    }
}

#[component]
pub fn LifecycleNoticeView(text: String) -> Element {
    let label = lifecycle_notice_divider_label(&text);
    rsx! {
        StatusDivider {
            label,
        }
    }
}

#[component]
pub fn SteeredConversationView() -> Element {
    rsx! {
        div { class: steered_conversation_class(),
            span { class: "block truncate text-token-conversation-summary-trailing",
                "Steered conversation"
            }
        }
    }
}

pub fn steered_conversation_class() -> &'static str {
    "px-4 py-2 text-sm text-muted"
}

pub(crate) fn lifecycle_notice_divider_label(text: &str) -> String {
    status_divider_display_label(text)
}

fn strip_status_prefix(text: &str) -> &str {
    let mut rest = text.trim_start();
    let mut stripped_marker = false;

    loop {
        let trimmed = rest.trim_start_matches(is_status_prefix_spacing);
        rest = trimmed;

        let Some(ch) = rest.chars().next() else {
            return rest;
        };

        if is_status_prefix_marker(ch) {
            stripped_marker = true;
            rest = &rest[ch.len_utf8()..];
            continue;
        }

        if stripped_marker && matches!(ch, ':' | '-' | '\u{2013}' | '\u{2014}') {
            rest = &rest[ch.len_utf8()..];
            continue;
        }

        return rest;
    }
}

fn is_status_prefix_marker(ch: char) -> bool {
    matches!(
        ch,
        '\u{2611}' | '\u{2705}' | '\u{2713}' | '\u{2714}' | '\u{2717}' | '\u{2718}'
    )
}

fn is_status_prefix_spacing(ch: char) -> bool {
    ch.is_whitespace() || matches!(ch, '\u{200b}' | '\u{fe0e}' | '\u{fe0f}')
}

/// Review mode entry/exit indicator.
#[component]
pub fn ReviewModeView(review: String) -> Element {
    rsx! {
        article { class: "py-2 px-4",
            div { class: "flex items-center gap-2 rounded px-3 py-2 text-sm text-muted",
                svg {
                    class: "size-4",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    path { d: "M12 20h9" }
                    path { d: "M16.5 3.5a2.121 2.121 0 013 3L7 19l-4 1 1-4L16.5 3.5z" }
                }
                span { "{review}" }
            }
        }
    }
}

#[cfg(test)]
#[path = "lifecycle_test.rs"]
mod lifecycle_test;
