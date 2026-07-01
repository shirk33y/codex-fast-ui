use dioxus::prelude::*;
use crate::types::Turn;
use super::sidebar::Sidebar;

/// Main layout: sidebar + conversation thread + composer.
#[component]
pub fn AppShell(
    turns: Vec<Turn>,
    title: Option<String>,
    error: Option<String>,
) -> Element {
    // Filter out empty turns
    let visible_turns: Vec<&Turn> = turns
        .iter()
        .filter(|t| t.user_message.is_some() || !t.items.is_empty())
        .collect();

    rsx! {
        div { class: "flex h-screen bg-page text-ink",
            Sidebar { turns: turns.clone(), title: title.clone() }

            div { class: "flex flex-1 flex-col min-w-0",
                main { class: "flex-1 overflow-y-auto",
                    if let Some(err) = error {
                        div { class: "flex items-center justify-center h-full",
                            div { class: "text-sm text-bad bg-panel rounded-lg p-4", "{err}" }
                        }
                    } else if visible_turns.is_empty() {
                        div { class: "flex items-center justify-center h-full",
                            div { class: "text-sm text-muted",
                                if turns.is_empty() {
                                    "No conversation data loaded."
                                } else {
                                    "All turns are empty."
                                }
                            }
                        }
                    } else {
                        div { class: "mx-auto max-w-3xl px-4",
                            for turn in &turns {
                                if turn.user_message.is_some() || !turn.items.is_empty() {
                                    TurnView { turn: turn.clone() }
                                }
                            }
                        }
                    }
                }

                div { class: "border-t border-line-soft bg-page",
                    div { class: "mx-auto max-w-3xl px-4 py-4",
                        Composer { }
                    }
                }
            }
        }
    }
}

/// Renders a single conversation turn: user message + all response items.
#[component]
fn TurnView(turn: Turn) -> Element {
    let command_count = turn.items.iter()
        .filter(|item| matches!(item, crate::types::ThreadItem::CommandExecution { .. }))
        .count();

    rsx! {
        div { class: "py-2",
            if let Some(user_text) = &turn.user_message {
                crate::render::UserMessageView { text: user_text.clone() }
            }
            if command_count > 0 {
                crate::render::WorkSummaryView {
                    duration_ms: turn.work_duration_ms,
                    command_count,
                }
            }
            for item in &turn.items {
                if !matches!(item, crate::types::ThreadItem::CommandExecution { .. }) {
                    {crate::render::render_item(item)}
                }
            }
        }
    }
}

/// Bottom composer bar (v1: static placeholder).
#[component]
fn Composer() -> Element {
    rsx! {
        div { class: "flex items-center gap-3 rounded-lg border border-line bg-panel px-4 py-3",
            button { class: "flex items-center justify-center size-8 rounded-md text-muted hover:text-ink hover:bg-panel-soft transition-colors",
                svg {
                    class: "size-5",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    line { x1: "12", y1: "5", x2: "12", y2: "19" }
                    line { x1: "5", y1: "12", x2: "19", y2: "12" }
                }
            }
            div { class: "flex-1 text-sm text-muted",
                "Loading session..."
            }
            button { class: "flex items-center justify-center size-8 rounded-md text-muted",
                svg {
                    class: "size-5",
                    view_box: "0 0 24 24",
                    fill: "currentColor",
                    path { d: "M2.01 21L23 12 2.01 3 2 10l15 2-15 2z" }
                }
            }
        }
    }
}
