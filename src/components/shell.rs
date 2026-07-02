use super::sidebar::Sidebar;
use crate::components::composer::{estimate_context_usage, Composer};
use crate::types::{ConversationSummary, ModelSummary, Turn};
use dioxus::prelude::*;

/// Main layout: sidebar + conversation thread + composer.
#[component]
pub fn AppShell(
    turns: Vec<Turn>,
    title: Option<String>,
    error: Option<String>,
    conversations: Vec<ConversationSummary>,
    selected_thread_id: Option<String>,
    list_error: Option<String>,
    models: Vec<ModelSummary>,
    selected_model: String,
    selected_effort: String,
    thread_status: Option<String>,
    composer_status: Option<String>,
    composer_error: Option<String>,
    sending: bool,
    on_select_thread: EventHandler<String>,
    on_select_model: EventHandler<String>,
    on_select_effort: EventHandler<String>,
    on_submit_prompt: EventHandler<String>,
) -> Element {
    // Filter out empty turns
    let visible_turns: Vec<&Turn> = turns
        .iter()
        .filter(|t| t.user_message.is_some() || !t.items.is_empty())
        .collect();
    let header_copy_text = header_copy_text(title.as_deref(), selected_thread_id.as_deref());

    rsx! {
        div { class: "flex h-screen bg-page text-ink",
            Sidebar {
                conversations,
                selected_thread_id: selected_thread_id.clone(),
                list_error,
                on_select_thread,
            }

            div { class: "relative flex flex-1 flex-col min-w-0",
                if let Some(title) = title {
                    header { class: "border-b border-line-soft bg-page/95 px-4 py-2",
                        div { class: "mx-auto flex max-w-5xl items-center gap-3",
                            div { class: "min-w-0 flex-1 truncate text-sm font-medium text-ink", "{title}" }
                            if let Some(thread_status) = thread_status.clone() {
                                div { class: "hidden shrink-0 items-center gap-1 text-xs text-muted sm:flex",
                                    span { class: status_dot_class(&thread_status) }
                                    span { "{thread_status}" }
                                }
                            }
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
                main { id: "thread-scroll", class: "flex-1 overflow-y-auto scroll-smooth",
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
                            for turn in visible_turns {
                                TurnView { turn: turn.clone() }
                            }
                        }
                    }
                }
                button {
                    id: "scroll-to-bottom",
                    class: "absolute bottom-24 right-5 hidden size-8 items-center justify-center rounded-full border border-line bg-panel text-muted shadow-lg hover:text-ink",
                    aria_label: "Scroll to bottom",
                    svg {
                        class: "size-4",
                        view_box: "0 0 20 20",
                        fill: "currentColor",
                        path { d: "M10 14.25a.75.75 0 0 1-.53-.22l-4-4a.75.75 0 1 1 1.06-1.06l2.72 2.72V4.5a.75.75 0 0 1 1.5 0v7.19l2.72-2.72a.75.75 0 1 1 1.06 1.06l-4 4a.75.75 0 0 1-.53.22Z" }
                    }
                }

                div { class: "border-t border-line-soft bg-page",
                    div { class: "mx-auto max-w-5xl px-4 py-1.5",
                        Composer {
                            models,
                            selected_model,
                            selected_effort,
                            context_usage: estimate_context_usage(&turns, Some(200_000)),
                            sending,
                            status: composer_status,
                            error: composer_error,
                            on_select_model,
                            on_select_effort,
                            on_submit_prompt,
                        }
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

fn status_dot_class(status: &str) -> &'static str {
    match status {
        "running" | "waiting on approval" | "waiting on input" => {
            "inline-block size-2 rounded-full bg-warn"
        }
        "system error" => "inline-block size-2 rounded-full bg-bad",
        _ => "inline-block size-2 rounded-full bg-muted",
    }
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
