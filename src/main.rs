mod app_server;
mod components;
mod render;
mod hooks;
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
    let cached_threads = use_signal(Vec::<ConversationSummary>::new);
    let initial_thread_id = initial_thread_id_from_url();
    let mut selected_thread_id = use_signal(|| initial_thread_id.clone());
    let selected_id_for_resource = selected_thread_id;
    let thread = use_resource(move || async move {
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

    use_effect({
        let mut cached_threads = cached_threads;
        let mut selected_thread_id = selected_thread_id;
        let thread_list = thread_list.clone();
        move || {
            if cached_threads.read().is_empty() {
                cached_threads.set(load_thread_cache());
            }

            let current_selection = selected_thread_id.read().clone();
            if current_selection.is_none() {
                let selected = initial_thread_id
                    .clone()
                    .or_else(|| cached_threads.read().first().map(|thread| thread.id.clone()))
                    .or_else(|| {
                        thread_list
                            .as_ref()
                            .and_then(|result| result.as_ref().ok())
                            .and_then(|list| list.first().map(|thread| thread.id.clone()))
                    });
                if let Some(thread_id) = selected {
                    selected_thread_id.set(Some(thread_id));
                }
            }

            if let Some(Ok(list)) = &thread_list {
                if *cached_threads.read() != *list {
                    cached_threads.set(list.clone());
                    save_thread_cache(list);
                }
            }
        }
    });

    use_effect({
        let selected_thread_id = selected_thread_id;
        move || {
            push_thread_id_to_url(selected_thread_id.read().as_deref());
        }
    });

    let conversations: Vec<ConversationSummary> = match thread_list {
        Some(Ok(list)) => list,
        _ => cached_threads.read().clone(),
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
            },
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn load_thread_cache() -> Vec<ConversationSummary> {
    let Some(window) = web_sys::window() else {
        return Vec::new();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return Vec::new();
    };
    let Ok(Some(raw)) = storage.get_item("codex-fast-ui.conversations") else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn load_thread_cache() -> Vec<ConversationSummary> {
    Vec::new()
}

#[cfg(target_arch = "wasm32")]
fn save_thread_cache(conversations: &[ConversationSummary]) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item(
                "codex-fast-ui.conversations",
                &serde_json::to_string(conversations).unwrap_or_default(),
            );
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn save_thread_cache(_conversations: &[ConversationSummary]) {}

#[cfg(target_arch = "wasm32")]
fn initial_thread_id_from_url() -> Option<String> {
    let window = web_sys::window()?;
    let search = window.location().search().ok()?;
    let params = web_sys::UrlSearchParams::new_with_str(&search).ok()?;
    params.get("thread")
}

#[cfg(not(target_arch = "wasm32"))]
fn initial_thread_id_from_url() -> Option<String> {
    None
}

#[cfg(target_arch = "wasm32")]
fn push_thread_id_to_url(thread_id: Option<&str>) {
    use wasm_bindgen::JsValue;

    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(history) = window.history() else {
        return;
    };
    let mut url = window.location().pathname().unwrap_or_default();
    if let Some(thread_id) = thread_id {
        url.push_str("?thread=");
        url.push_str(thread_id);
    }
    let _ = history.push_state_with_url(&JsValue::NULL, "", Some(&url));
}

#[cfg(not(target_arch = "wasm32"))]
fn push_thread_id_to_url(_thread_id: Option<&str>) {}

#[cfg(test)]
mod hooks_test;
