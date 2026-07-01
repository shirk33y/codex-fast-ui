use crate::hooks::run_status::{derive_run_status, RunStatusKind};
use crate::types::ThreadItem;
use dioxus_native::prelude::*;

/// Status bar component showing run status.
/// Renders "Running: command", "Ran: command", "Thought for X.Xs", etc.
#[component]
pub fn StatusBar(item: ThreadItem) -> Element {
    let status = use_memo(move || derive_run_status(&item));

    let content = match &*status.read() {
        None => rsx! { "" },
        Some(status) => {
            let (icon, color_class) = match status.kind {
                RunStatusKind::Running => ("...", "text-yellow-500"),
                RunStatusKind::Ran => ("ok", "text-green-500"),
                RunStatusKind::Thinking => ("...", "text-blue-400"),
                RunStatusKind::Thought => ("ok", "text-muted-foreground"),
                RunStatusKind::Error => ("err", "text-red-500"),
            };

            rsx! {
                div { class: "flex items-center gap-2 text-xs py-1 px-2 rounded bg-muted/30",
                    span { class: "{color_class}", "{icon}" }
                    span { class: "text-muted-foreground", "{status.label}" }
                }
            }
        }
    };

    content
}

/// Combined status with spinner for active items.
#[component]
pub fn StatusWithSpinner(item: ThreadItem) -> Element {
    let status_item = item.clone();
    let status = use_memo(move || derive_run_status(&status_item));

    let content = match &*status.read() {
        None => rsx! { "" },
        Some(status) => {
            let is_active = matches!(
                status.kind,
                RunStatusKind::Running | RunStatusKind::Thinking
            );

            rsx! {
                div { class: "flex items-center gap-2 text-xs py-1",
                    if is_active {
                        crate::components::knight_rider::KnightRiderSpinner {
                            active: true,
                            trail_steps: 6,
                            color: "#ff5555",
                        }
                    }
                    StatusBar { item: item.clone() }
                }
            }
        }
    };

    content
}
