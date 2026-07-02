use super::sidebar::Sidebar;
use crate::types::{ConversationSummary, Turn};
use dioxus_native::prelude::*;

/// Main layout: sidebar + conversation thread + composer.
#[component]
pub fn AppShell(
    turns: Vec<Turn>,
    title: Option<String>,
    error: Option<String>,
    conversations: Vec<ConversationSummary>,
    selected_thread_id: Option<String>,
    list_error: Option<String>,
    on_select_thread: EventHandler<String>,
) -> Element {
    // Filter out empty turns
    let visible_turns: Vec<&Turn> = turns
        .iter()
        .filter(|t| t.user_message.is_some() || !t.items.is_empty())
        .collect();
    let turns_for_render = turns.clone();
    let rendered_turns = use_memo(move || {
        turns_for_render
            .iter()
            .filter(|turn| turn.user_message.is_some() || !turn.items.is_empty())
            .map(|turn| rsx! { TurnView { turn: turn.clone() } })
            .collect::<Vec<_>>()
    });
    let header_copy_text = header_copy_text(title.as_deref(), selected_thread_id.as_deref());

    rsx! {
        div { class: "flex h-screen bg-page text-ink",
            Sidebar {
                conversations,
                selected_thread_id: selected_thread_id.clone(),
                list_error,
                on_select_thread,
            }

            div { class: "flex flex-1 flex-col min-w-0",
                if let Some(title) = title {
                    header { class: "border-b border-line-soft bg-page/95 px-4 py-2",
                        div { class: "mx-auto flex max-w-5xl items-center gap-3",
                            div { class: "min-w-0 flex-1 truncate text-sm font-medium text-ink", "{title}" }
                            if let Some(copy_text) = header_copy_text.clone() {
                                button {
                                    class: "inline-flex shrink-0 items-center gap-1 rounded-md border border-line-soft px-2 py-1 text-xs text-muted hover:border-line hover:text-ink hover:bg-panel-soft",
                                    aria_label: "Copy conversation identifier",
                                    onclick: move |_| crate::platform::copy_text(copy_text.clone()),
                                    svg {
                                        class: "size-3.5",
                                        view_box: "0 0 20 20",
                                        fill: "currentColor",
                                        path { d: "M6 2.75A1.75 1.75 0 0 0 4.25 4.5v8A1.75 1.75 0 0 0 6 14.25h1.5v1.25A1.75 1.75 0 0 0 9.25 17.25h4.5A1.75 1.75 0 0 0 15.5 15.5v-8a1.75 1.75 0 0 0-1.75-1.75H12.25V4.5A1.75 1.75 0 0 0 10.5 2.75H6Zm6.25 3.5H6a.25.25 0 0 0-.25.25v8c0 .138.112.25.25.25h1.5V7.25A1.75 1.75 0 0 1 9.25 5.5h3Zm-2.5-2.25a.25.25 0 0 0-.25.25V6h3.25a.25.25 0 0 0-.25-.25H9.75Z" }
                                    }
                                    span { "Copy" }
                                }
                            }
                        }
                    }
                }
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
                        div { class: "mx-auto max-w-5xl px-4 py-1.5",
                            for turn_node in rendered_turns.read().iter().cloned() {
                                {turn_node}
                            }
                        }
                    }
                }

                div { class: "border-t border-line-soft bg-page",
                    div { class: "mx-auto max-w-5xl px-4 py-1.5",
                        Composer { }
                    }
                }
            }
        }
    }
}

fn header_copy_text(title: Option<&str>, selected_thread_id: Option<&str>) -> Option<String> {
    selected_thread_id.map(str::to_string).or_else(|| {
        title
            .filter(|value| !value.trim().is_empty())
            .map(str::to_string)
    })
}

#[cfg(test)]
#[path = "shell_test.rs"]
mod shell_test;

/// Renders a single conversation turn: user message + all response items.
#[component]
fn TurnView(turn: Turn) -> Element {
    rsx! {
        div {
            class: "py-0.5",
            style: "content-visibility: auto; contain-intrinsic-size: 280px;",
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
        div { class: "flex items-center gap-3 rounded-md border border-line bg-panel px-3 py-1.5",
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
                "Read-only history view"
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
