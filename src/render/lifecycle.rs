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
pub fn FileChangeView(
    status: String,
    entries: Vec<FileChangeEntry>,
    is_turn_active: bool,
) -> Element {
    let summary = file_change_summary_label(&status, &entries);
    let has_diff = entries
        .iter()
        .any(|entry| file_change_diff_details(entry).is_some());

    rsx! {
        article { class: "cfu-live-chunk px-2 py-1",
            if has_diff {
                details { class: "group", open: is_turn_active,
                    summary { class: crate::render::tool_class1_summary_class(),
                        IconFile { }
                        span { class: "min-w-0 flex-1 truncate", "{summary}" }
                        svg {
                            class: "size-4 shrink-0 transition-transform group-open:rotate-180",
                            view_box: "0 0 20 20",
                            fill: "currentColor",
                            path { d: "M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z" }
                        }
                    }
                    FileChangeDiffBody { entries: entries.clone(), is_turn_active }
                }
            } else {
                div { class: crate::render::tool_class1_row_class(),
                    IconFile { }
                    span { class: "min-w-0 truncate", "{summary}" }
                }
            }
        }
    }
}

#[component]
fn FileChangeDiffBody(entries: Vec<FileChangeEntry>, is_turn_active: bool) -> Element {
    rsx! {
        div { class: file_change_diff_body_class(),
            for (entry_index, entry) in entries.into_iter().enumerate() {
                if let Some(diff) = file_change_diff_details(&entry) {
                    FileDiffBlock {
                        key: "{file_change_entry_key(&entry, entry_index)}",
                        entry,
                        diff,
                        is_turn_active,
                    }
                }
            }
        }
    }
}

fn file_change_entry_key(entry: &FileChangeEntry, index: usize) -> String {
    format!("file-change:{index}:{}:{}", entry.change_type, entry.path)
}

#[component]
fn FileDiffBlock(entry: FileChangeEntry, diff: String, is_turn_active: bool) -> Element {
    let rows = file_diff_rows(&diff);
    let mut expanded = use_signal(|| false);
    let body_class = if expanded() {
        "max-h-[20rem] overflow-auto py-1 font-mono text-[12px] leading-5"
    } else {
        "max-h-[7.5rem] overflow-auto py-1 font-mono text-[12px] leading-5"
    };
    let has_hidden_rows = rows.len() > 6;
    rsx! {
        div { class: file_diff_card_class(),
            div { class: "flex items-center gap-2 border-b border-line-soft bg-panel/45 px-3 py-1.5 text-xs",
                span { class: "min-w-0 flex-1 truncate text-muted", "{file_display_name(&entry.path)}" }
                span { class: "shrink-0 text-[#85cfa6]", "+{entry.additions}" }
                span { class: "shrink-0 text-[#d99aa7]", "-{entry.deletions}" }
            }
            div { class: "relative group/diff-output",
                pre {
                    class: "{body_class}",
                    "data-testid": "file-change-diff-body",
                    "data-autoscroll-output": "true",
                    "data-full-output": if is_turn_active { "false" } else { "true" },
                    for row in rows {
                        div { class: "{file_diff_line_class(&row.text)}",
                            span { class: "select-none text-right text-faint/55", "{row.old_line}" }
                            span { class: "select-none text-right text-faint/55", "{row.new_line}" }
                            span { class: "min-w-0 whitespace-pre", "{row.text}" }
                        }
                    }
                }
                if has_hidden_rows {
                    button {
                        class: file_diff_expand_class(),
                        type: "button",
                        aria_label: if expanded() { "Show compact diff" } else { "Expand diff" },
                        "data-testid": "file-change-diff-expand",
                        onclick: move |_| expanded.toggle(),
                        svg {
                            class: if expanded() { "size-4 rotate-180 opacity-0 transition-opacity group-hover/diff-output:opacity-100" } else { "size-4 opacity-0 transition-opacity group-hover/diff-output:opacity-100" },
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

pub(crate) fn file_change_diff_body_class() -> &'static str {
    "mt-1 space-y-2"
}

pub(crate) fn file_diff_card_class() -> &'static str {
    "overflow-hidden rounded-lg border border-line-soft bg-code"
}

pub(crate) fn file_diff_expand_class() -> &'static str {
    "absolute inset-x-0 bottom-0 flex h-8 items-end justify-center bg-gradient-to-t from-code via-code/85 to-transparent pb-1 text-muted transition-colors duration-150 ease-out hover:via-code hover:to-code/50 hover:text-ink"
}

pub(crate) fn file_diff_line_class(line: &str) -> &'static str {
    if line.starts_with("+++") || line.starts_with("---") {
        "grid grid-cols-[2.25rem_2.25rem_minmax(0,1fr)] bg-[#8799ba]/10 px-3 text-[#b9c8df]"
    } else if line.starts_with("@@") {
        "grid grid-cols-[2.25rem_2.25rem_minmax(0,1fr)] bg-[#8fa7c7]/10 px-3 text-[#c5d3e4]"
    } else if line.starts_with('+') {
        "grid grid-cols-[2.25rem_2.25rem_minmax(0,1fr)] border-l-4 border-[#42d98b] bg-[#84b99b]/12 px-2 text-[#bee1c9]"
    } else if line.starts_with('-') {
        "grid grid-cols-[2.25rem_2.25rem_minmax(0,1fr)] border-l-4 border-[#dd7788] bg-[#c68d99]/12 px-2 text-[#e6bbc3]"
    } else {
        "grid grid-cols-[2.25rem_2.25rem_minmax(0,1fr)] px-3 text-faint/80"
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileDiffRow {
    old_line: String,
    new_line: String,
    text: String,
}

pub(crate) fn file_diff_rows(diff: &str) -> Vec<FileDiffRow> {
    let mut old_line = 0_usize;
    let mut new_line = 0_usize;
    let mut rows = Vec::new();

    for text in diff.lines() {
        if let Some((old_start, new_start)) = file_diff_hunk_starts(text) {
            old_line = old_start;
            new_line = new_start;
            rows.push(FileDiffRow {
                old_line: String::new(),
                new_line: String::new(),
                text: text.to_string(),
            });
            continue;
        }

        let (old_number, new_number) = if text.starts_with("+++") || text.starts_with("---") {
            (None, None)
        } else if text.starts_with('+') {
            let number = new_line;
            new_line = new_line.saturating_add(1);
            (None, Some(number))
        } else if text.starts_with('-') {
            let number = old_line;
            old_line = old_line.saturating_add(1);
            (Some(number), None)
        } else if text.starts_with(' ') {
            let numbers = (Some(old_line), Some(new_line));
            old_line = old_line.saturating_add(1);
            new_line = new_line.saturating_add(1);
            numbers
        } else {
            (None, None)
        };
        rows.push(FileDiffRow {
            old_line: old_number
                .map(|number| number.to_string())
                .unwrap_or_default(),
            new_line: new_number
                .map(|number| number.to_string())
                .unwrap_or_default(),
            text: text.to_string(),
        });
    }
    rows
}

fn file_diff_hunk_starts(line: &str) -> Option<(usize, usize)> {
    let mut parts = line.split_whitespace();
    if parts.next()? != "@@" {
        return None;
    }
    let old = file_diff_hunk_start(parts.next()?)?;
    let new = file_diff_hunk_start(parts.next()?)?;
    Some((old, new))
}

fn file_diff_hunk_start(range: &str) -> Option<usize> {
    range
        .strip_prefix('-')
        .or_else(|| range.strip_prefix('+'))?
        .split(',')
        .next()?
        .parse()
        .ok()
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

fn file_change_action_label(change_type: &str) -> &'static str {
    match change_type.trim().to_ascii_lowercase().as_str() {
        "add" | "create" | "created" => "Created",
        "delete" | "remove" | "removed" | "deleted" => "Deleted",
        _ => "Edited",
    }
}

pub(crate) fn file_change_summary_label(status: &str, entries: &[FileChangeEntry]) -> String {
    match entries {
        [] => status.trim().to_string(),
        [entry] => file_change_entry_summary_label(entry),
        _ => {
            let additions = entries.iter().map(|entry| entry.additions).sum::<usize>();
            let deletions = entries.iter().map(|entry| entry.deletions).sum::<usize>();
            let action = file_change_group_action_label(entries);
            format!(
                "{action} {} files - +{additions} -{deletions}",
                entries.len()
            )
        }
    }
}

pub(crate) fn file_change_entry_summary_label(entry: &FileChangeEntry) -> String {
    let action = file_change_action_label(&entry.change_type);
    let name = file_display_name(&entry.path);
    format!(
        "{action} file - {name} - +{} -{}",
        entry.additions, entry.deletions
    )
}

fn file_change_group_action_label(entries: &[FileChangeEntry]) -> &'static str {
    let Some(first) = entries.first() else {
        return "Edited";
    };
    let first_action = file_change_action_label(&first.change_type);
    if entries
        .iter()
        .all(|entry| file_change_action_label(&entry.change_type) == first_action)
    {
        first_action
    } else {
        "Changed"
    }
}

fn file_display_name(path: &str) -> String {
    let name = file_name(path);
    if name.trim().is_empty() {
        "file".to_string()
    } else {
        name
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
