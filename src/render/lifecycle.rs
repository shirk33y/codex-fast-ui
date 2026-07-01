use crate::types::FileChangeEntry;
use dioxus_native::prelude::*;

/// File change / patch applied indicator.
#[component]
pub fn FileChangeView(status: String, entries: Vec<FileChangeEntry>) -> Element {
    rsx! {
        article { class: "py-2 px-4 space-y-2",
            div { class: "flex items-center gap-2 text-sm text-muted",
                IconFile { }
                span { "{status}" }
            }
            for entry in entries {
                FileResourceCard { entry: entry.clone() }
                FileDiffCard { entry }
            }
        }
    }
}

#[component]
fn FileResourceCard(entry: FileChangeEntry) -> Element {
    let name = file_name(&entry.path);
    rsx! {
        div { class: "flex items-center justify-between rounded border border-line bg-panel px-3 py-2 text-sm text-ink",
            div { class: "flex min-w-0 items-center gap-2",
                IconFile { }
                div { class: "min-w-0",
                    div { class: "truncate font-medium", "{name}" }
                    div { class: "text-xs text-muted", "Document · MD" }
                }
            }
            div { class: "text-xs text-muted", "Open" }
        }
    }
}

#[component]
fn FileDiffCard(entry: FileChangeEntry) -> Element {
    let name = file_name(&entry.path);
    let action = if entry.change_type == "add" {
        "Edited"
    } else {
        "Edited"
    };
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

/// Context compaction notice.
#[component]
pub fn ContextCompactionView() -> Element {
    rsx! {
        article { class: "py-2 px-4",
            div { class: "flex items-center gap-2 rounded px-3 py-2 text-sm text-muted italic",
                svg {
                    class: "size-4",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    path { d: "M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1z" }
                    line { x1: "4", y1: "22", x2: "4", y2: "15" }
                }
                span { "Context window compacted" }
            }
        }
    }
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
