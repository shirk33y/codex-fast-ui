use dioxus::prelude::*;

/// File change / patch applied indicator.
#[component]
pub fn FileChangeView(status: String) -> Element {
    let color = match status.as_str() {
        "applied" => "text-[#6ee7b7]",
        _ => "text-[#b4b4b4]",
    };

    rsx! {
        article { class: "py-2 px-4",
            div { class: "flex items-center gap-2 rounded-lg px-3 py-2 text-sm {color}",
                svg {
                    class: "size-4",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    path { d: "M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z" }
                    polyline { points: "14 2 14 8 20 8" }
                }
                span { "File changes {status}" }
            }
        }
    }
}

/// Context compaction notice.
#[component]
pub fn ContextCompactionView() -> Element {
    rsx! {
        article { class: "py-2 px-4",
            div { class: "flex items-center gap-2 rounded-lg px-3 py-2 text-sm text-[#8b8b8b] italic",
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
            div { class: "flex items-center gap-2 rounded-lg px-3 py-2 text-sm text-[#8b8b8b]",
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
