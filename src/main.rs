mod types;
mod state;
mod render;
mod components;

use dioxus::prelude::*;

fn main() {
    launch(app);
}

fn app() -> Element {
    rsx! {
        SuspenseBoundary {
            fallback: move |_| rsx! {
                div { class: "flex items-center justify-center h-screen bg-page",
                    div { class: "text-sm text-muted", "Loading session..." }
                }
            },
            AppContent { }
        }
    }
}

#[component]
fn AppContent() -> Element {
    let session = state::use_session_data();
    let result = session.read().clone();

    match result {
        Some(Ok(turns)) => {
            rsx! { components::shell::AppShell { turns, title: None, error: None } }
        }
        Some(Err(err)) => {
            rsx! { components::shell::AppShell { turns: vec![], title: None, error: Some(err) } }
        }
        None => {
            rsx! {
                div { class: "flex items-center justify-center h-screen bg-page",
                    div { class: "text-sm text-muted", "Loading session..." }
                }
            }
        }
    }
}
