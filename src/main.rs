mod app_server;
mod components;
mod render;
mod state;
mod types;

use dioxus::prelude::*;
use types::{ConversationSummary, Turn};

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
    let threads = use_resource(app_server::list_threads);
    let mut selected_thread_id = use_signal(|| None::<String>);
    let selected_id_for_resource = selected_thread_id;
    let mut thread = use_resource(move || async move {
        match selected_id_for_resource.read().clone() {
            Some(id) => app_server::read_thread(id)
                .await
                .map(|thread| (Some(thread.summary.title.clone()), thread.turns, None)),
            None => state::load_session_file()
                .await
                .map(|turns| (Some("Local fixture".to_string()), turns, None))
                .map_err(dioxus::prelude::ServerFnError::new),
        }
    });

    let thread_list = threads.read().clone();
    let thread_result = thread.read().clone();

    if selected_thread_id.read().is_none() {
        if let Some(Ok(list)) = &thread_list {
            if let Some(first) = list.first() {
                selected_thread_id.set(Some(first.id.clone()));
            }
        }
    }

    let conversations: Vec<ConversationSummary> = match thread_list {
        Some(Ok(list)) => list,
        _ => Vec::new(),
    };
    let (title, turns, error): (Option<String>, Vec<Turn>, Option<String>) = match thread_result {
        Some(Ok((title, turns, error))) => (title, turns, error),
        Some(Err(err)) => (None, Vec::new(), Some(err.to_string())),
        None => (None, Vec::new(), None),
    };
    let list_error = match threads.read().as_ref() {
        Some(Err(err)) => Some(err.to_string()),
        _ => None,
    };

    rsx! {
        components::shell::AppShell {
            turns,
            title,
            error,
            conversations,
            selected_thread_id: selected_thread_id.read().clone(),
            list_error,
            on_select_thread: move |thread_id: String| {
                selected_thread_id.set(Some(thread_id));
                thread.restart();
            },
        }
    }
}
