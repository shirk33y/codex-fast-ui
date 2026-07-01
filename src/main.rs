// Codex Fast UI — Dioxus native Codex conversation renderer.
// v1: renders from JSON transcript files.

mod types;
mod state;
mod render;
mod components;

use dioxus::prelude::*;

const STYLE_CSS: &str = r#"
    body {
        font-family: Inter, ui-sans-serif, system-ui, -apple-system, sans-serif;
        background: #212121;
        color: #ececec;
    }
    .prose {
        max-width: none;
    }
    .prose p {
        margin: 0.5em 0;
    }
    .prose code {
        background: #171717;
        padding: 0.125em 0.375em;
        border-radius: 3px;
        font-size: 0.875em;
    }
    .prose pre {
        background: #171717;
        padding: 1em;
        border-radius: 4px;
        overflow-x: auto;
    }
    .prose pre code {
        background: transparent;
        padding: 0;
        border-radius: 0;
    }
"#;

fn main() {
    launch(app);
}

fn app() -> Element {
    rsx! {
        document::Link {
            rel: "stylesheet",
            href: "https://cdn.jsdelivr.net/npm/@tailwindcss/browser@4.3.2/dist/index.global.min.js",
        }
        document::Style {
            dangerous_inner_html: STYLE_CSS,
        }
        SuspenseBoundary {
            fallback: move |_| rsx! {
                div { class: "flex items-center justify-center h-screen bg-[#212121]",
                    div { class: "text-sm text-[#8b8b8b]", "Loading session..." }
                }
            },
            AppContent { }
        }
    }
}

/// Inner component that reads the session resource.
#[component]
fn AppContent() -> Element {
    let session = state::use_session_data();
    let result = session.read().clone();

    match result {
        Some(Ok(turns)) => {
            rsx! {
                components::shell::AppShell {
                    turns,
                    title: None,
                    error: None,
                }
            }
        }
        Some(Err(err)) => {
            rsx! {
                components::shell::AppShell {
                    turns: vec![],
                    title: None,
                    error: Some(err),
                }
            }
        }
        None => {
            rsx! {
                div { class: "flex items-center justify-center h-screen bg-[#212121]",
                    div { class: "text-sm text-[#8b8b8b]", "Loading session..." }
                }
            }
        }
    }
}
