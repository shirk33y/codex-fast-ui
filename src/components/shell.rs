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
        div { class: "flex h-screen bg-[#212121] text-[#ececec]",
            Sidebar { turns: turns.clone(), title: title.clone() }

            div { class: "flex flex-1 flex-col min-w-0",
                main { class: "flex-1 overflow-y-auto",
                    if let Some(err) = error {
                        div { class: "flex items-center justify-center h-full",
                            div { class: "text-sm text-[#fca5a5] bg-[#262626] rounded-lg p-4", "{err}" }
                        }
                    } else if visible_turns.is_empty() {
                        div { class: "flex items-center justify-center h-full",
                            div { class: "text-sm text-[#8b8b8b]",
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

                div { class: "border-t border-[#2f2f2f] bg-[#212121]",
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
    rsx! {
        div { class: "py-2",
            if let Some(user_text) = &turn.user_message {
                crate::render::UserMessageView { text: user_text.clone() }
            }
            for item in &turn.items {
                {crate::render::render_item(item)}
            }
        }
    }
}

/// Bottom composer bar (v1: static placeholder).
#[component]
fn Composer() -> Element {
    rsx! {
        div { class: "flex items-center gap-3 rounded-lg border border-[#3f3f3f] bg-[#262626] px-4 py-3",
            button { class: "flex items-center justify-center size-8 rounded-md text-[#8b8b8b] hover:text-[#ececec] hover:bg-[#303030] transition-colors",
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
            div { class: "flex-1 text-sm text-[#8b8b8b]",
                "Loading session..."
            }
            button { class: "flex items-center justify-center size-8 rounded-md text-[#8b8b8b]",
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
