use crate::hooks::run_status::{derive_run_status, RunStatusKind};
use crate::types::ThreadItem;
use dioxus::prelude::*;

/// Status bar component showing run status
/// Displays "Running: command", "Ran: command", "Thought for X.Xs", etc.
#[component]
pub fn StatusBar(
    item: ThreadItem,
) -> Element {
    let status = use_memo(move |_| derive_run_status(&item));
    
    match &*status.read() {
        None => rsx! { "" },
        Some(status) => {
            let (icon, color_class) = match status.kind {
                RunStatusKind::Running => ("⟳", "text-yellow-500"),
                RunStatusKind::Ran => ("✓", "text-green-500"),
                RunStatusKind::Thinking => ("⟳", "text-blue-400"),
                RunStatusKind::Thought => ("✓", "text-muted-foreground"),
                RunStatusKind::Error => ("✗", "text-red-500"),
            };
            
            rsx! {
                div { class: "flex items-center gap-2 text-xs py-1 px-2 rounded bg-muted/30",
                    span { class: "{color_class}", "{icon}" }
                    span { class: "text-muted-foreground", "{status.label}" }
                }
            }
        }
    }
}

/// Combined status with spinner for active items
#[component]
pub fn StatusWithSpinner(
    item: ThreadItem,
) -> Element {
    let status = use_memo(move |_| derive_run_status(&item));
    
    match &*status.read() {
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
                            inactive_color: "#330000",
                        }
                    }
                    StatusBar { item: item.clone() }
                }
            }
        }
    }
}
