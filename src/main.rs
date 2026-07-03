mod app_server;
mod components;
mod hooks;
mod platform;
mod render;
mod state;
mod types;

use components::shell::{AppNotice, AppNoticeTone};
use dioxus::prelude::*;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
use dioxus_native::{Config, LogicalSize, WindowAttributes};
use types::{ConversationSummary, ModelSummary, PendingRequestAction, Turn};

const APP_STYLESHEET: &str = include_str!("../public/tailwind.generated.css");
const DEFAULT_MODEL: &str = "opencode-zen/big-pickle";
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const SELECTED_MODEL_STORAGE_KEY: &str = "codex-fast-ui.selected-model";

#[derive(Clone, Debug, PartialEq)]
struct LiveThreadSnapshot {
    thread_id: String,
    title: Option<String>,
    turns: Vec<Turn>,
    error: Option<String>,
    status: Option<String>,
    cwd: Option<String>,
}

fn main() {
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    dioxus_native::launch_cfg(
        app,
        vec![],
        vec![Box::new(Config::new().with_window_attributes(
            WindowAttributes::default().with_surface_size(LogicalSize::new(1280.0, 800.0)),
        ))],
    );

    #[cfg(not(feature = "native"))]
    dioxus::launch(app);
}

fn app() -> Element {
    rsx! {
        document::Style { "{APP_STYLESHEET}" }
        document::Script { src: "/autoscroll.js" }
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
    let models = use_resource(app_server::list_models);
    let cached_threads = use_signal(Vec::<ConversationSummary>::new);
    let initial_thread_id = initial_thread_id_from_url();
    let mut selected_thread_id = use_signal(|| initial_thread_id.clone());
    let mut selected_model = use_signal(load_selected_model);
    let mut selected_effort = use_signal(String::new);
    let mut composer_status = use_signal(|| None::<String>);
    let mut composer_error = use_signal(|| None::<String>);
    let mut live_thread_snapshot = use_signal(|| None::<LiveThreadSnapshot>);
    let sending_prompt = use_signal(|| false);
    let refresh_nonce = use_signal(|| 0_u64);
    let selected_id_for_resource = selected_thread_id;
    let thread = use_resource(move || async move {
        let _refresh = refresh_nonce();
        let selected_id = selected_id_for_resource();
        match selected_id {
            Some(id) => app_server::read_thread(id).await.map(|thread| {
                (
                    thread.title,
                    thread.turns,
                    thread.error,
                    thread.status,
                    thread.cwd,
                )
            }),
            None => state::load_session_file()
                .await
                .map(|turns| (Some("Local fixture".to_string()), turns, None, None, None))
                .map_err(ServerFnError::new),
        }
    });

    let thread_list = threads.read().clone();
    let thread_result = thread.read().clone();
    let model_result = models.read().clone();

    use_effect({
        let mut cached_threads = cached_threads;
        let mut selected_thread_id = selected_thread_id;
        let thread_list = thread_list.clone();
        move || {
            if cached_threads.peek().is_empty() {
                cached_threads.set(load_thread_cache());
            }

            let current_selection_is_none = { selected_thread_id.peek().is_none() };
            if current_selection_is_none {
                let cached_threads_snapshot = { cached_threads.peek().clone() };
                let thread_list_snapshot = thread_list
                    .as_ref()
                    .and_then(|result| result.as_ref().ok())
                    .map(|response| response.conversations.as_slice());
                if let Some(thread_id) = choose_selected_thread_id(
                    initial_thread_id.clone(),
                    &cached_threads_snapshot,
                    thread_list_snapshot,
                ) {
                    selected_thread_id.set(Some(thread_id));
                }
            }

            if let Some(Ok(list)) = &thread_list {
                let conversations = list.conversations.clone();
                let cache_differs =
                    { cached_threads.peek().as_slice() != conversations.as_slice() };
                if cache_differs {
                    cached_threads.set(conversations.clone());
                    save_thread_cache(&conversations);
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

    use_effect({
        let model_result = model_result.clone();
        let mut selected_model = selected_model;
        move || {
            if !selected_model.peek().trim().is_empty() {
                return;
            }
            if let Some(Ok(response)) = &model_result {
                if let Some(model) = choose_default_model(&response.models) {
                    selected_model.set(model);
                }
            }
        }
    });

    use_effect({
        let selected_model = selected_model;
        move || {
            save_selected_model(&selected_model.read());
        }
    });

    let conversations: Vec<ConversationSummary> = match thread_list {
        Some(Ok(list)) => list.conversations,
        _ => cached_threads.read().clone(),
    };
    let selected_id = selected_thread_id.read().clone();
    let loaded_thread =
        live_snapshot_for_selected(live_thread_snapshot.read().as_ref(), selected_id.as_deref())
            .unwrap_or_else(|| match thread_result {
                Some(Ok((title, turns, error, status, cwd))) => (title, turns, error, status, cwd),
                Some(Err(err)) => (
                    None,
                    Vec::new(),
                    Some(app_server::user_facing_error_message(err)),
                    None,
                    None,
                ),
                None => (None, Vec::new(), None, None, None),
            });
    let (title, turns, error, thread_status, thread_cwd) = loaded_thread;
    let list_error = match threads.read().as_ref() {
        Some(Ok(list)) => list.error.clone(),
        Some(Err(err)) => Some(app_server::user_facing_error_message(err)),
        _ => None,
    };
    let (model_list, model_error): (Vec<ModelSummary>, Option<String>) = match model_result {
        Some(Ok(response)) => (response.models, response.error),
        Some(Err(err)) => (
            fallback_models(),
            Some(app_server::user_facing_error_message(err)),
        ),
        None => (fallback_models(), None),
    };
    let composer_status_value = composer_status.read().clone().or_else(|| {
        thread_status
            .as_ref()
            .map(|status| format!("Thread {status}"))
    });
    let composer_error_value = composer_error.read().clone().or(model_error);
    let notice = app_notice(
        composer_error_value.as_deref(),
        error.as_deref(),
        list_error.as_deref(),
        composer_status_value.as_deref(),
        thread_status.as_deref(),
    );
    let current_cwd = thread_cwd.clone().or_else(|| {
        selected_thread_id.read().as_ref().and_then(|selected_id| {
            conversations
                .iter()
                .find(|conversation| &conversation.id == selected_id)
                .map(|conversation| conversation.cwd.clone())
        })
    });

    rsx! {
        components::shell::AppShell {
            turns,
            title,
            error,
            conversations,
            selected_thread_id: selected_thread_id.read().clone(),
            list_error,
            models: model_list,
            selected_model: selected_model.read().clone(),
            selected_effort: selected_effort.read().clone(),
            thread_status,
            composer_status: composer_status_value,
            composer_error: composer_error_value,
            notice,
            pending_requests: Vec::new(),
            sending: sending_prompt(),
            on_select_thread: move |thread_id: String| {
                composer_error.set(None);
                composer_status.set(None);
                live_thread_snapshot.set(None);
                selected_thread_id.set(Some(thread_id));
            },
            on_select_model: move |model: String| {
                selected_model.set(model);
            },
            on_select_effort: move |effort: String| {
                selected_effort.set(effort);
            },
            on_submit_prompt: move |prompt: String| {
                let request = app_server::PromptSubmitRequest {
                    thread_id: selected_thread_id.read().clone(),
                    prompt,
                    model: optional_string(selected_model.read().clone()),
                    effort: optional_string(selected_effort.read().clone()),
                    cwd: current_cwd.clone(),
                };
                let mut selected_thread_id = selected_thread_id;
                let mut thread_resource = thread;
                let mut live_thread_snapshot = live_thread_snapshot;
                let refresh_nonce = refresh_nonce;
                let mut composer_status = composer_status;
                let mut composer_error = composer_error;
                let mut sending_prompt = sending_prompt;
                spawn(async move {
                    composer_error.set(None);
                    composer_status.set(Some("Submitting...".to_string()));
                    sending_prompt.set(true);
                    bump_refresh(refresh_nonce);
                    match app_server::submit_prompt(request).await {
                        Ok(response) => {
                            sending_prompt.set(false);
                            if let Some(error) = response.error {
                                composer_error.set(Some(error));
                                composer_status.set(None);
                                return;
                            }
                            let active_thread_id = response.thread_id.clone();
                            if let Some(thread_id) = &active_thread_id {
                                selected_thread_id.set(Some(thread_id.clone()));
                            }
                            let auto_actions = app_server::auto_response_actions_from_frames(
                                &response.pushed_frames,
                            );
                            if !auto_actions.is_empty() {
                                composer_status.set(Some("Auto-approving requests...".to_string()));
                                for action in auto_actions {
                                    match app_server::respond_to_pending_request(action).await {
                                        Ok(result) => {
                                            if let Some(error) = result.error {
                                                composer_error.set(Some(error));
                                                composer_status.set(None);
                                                return;
                                            }
                                        }
                                        Err(err) => {
                                            composer_error.set(Some(
                                                app_server::user_facing_error_message(err),
                                            ));
                                            composer_status.set(None);
                                            return;
                                        }
                                    }
                                }
                            }
                            if let Some(thread_id) = active_thread_id.as_deref() {
                                refresh_live_thread_snapshot(
                                    thread_id,
                                    &mut live_thread_snapshot,
                                )
                                .await;
                            }
                            composer_status.set(Some("Streaming response...".to_string()));
                            refresh_for_live_turn(
                                active_thread_id.as_deref(),
                                &mut live_thread_snapshot,
                                &mut thread_resource,
                                refresh_nonce,
                            )
                            .await;
                            composer_status.set(None);
                        }
                        Err(err) => {
                            sending_prompt.set(false);
                            composer_error.set(Some(app_server::user_facing_error_message(err)));
                            composer_status.set(None);
                        }
                    }
                });
            },
            on_respond_pending_request: move |action: PendingRequestAction| {
                let mut composer_status = composer_status;
                let mut composer_error = composer_error;
                let mut thread_resource = thread;
                let mut live_thread_snapshot = live_thread_snapshot;
                let refresh_nonce = refresh_nonce;
                let active_thread_id = selected_thread_id.read().clone();
                spawn(async move {
                    composer_error.set(None);
                    composer_status.set(Some("Sending response...".to_string()));
                    match app_server::respond_to_pending_request(action).await {
                        Ok(result) => {
                            if let Some(error) = result.error {
                                composer_error.set(Some(error));
                                composer_status.set(None);
                                return;
                            }
                            composer_status.set(Some("Streaming response...".to_string()));
                            refresh_for_live_turn(
                                active_thread_id.as_deref(),
                                &mut live_thread_snapshot,
                                &mut thread_resource,
                                refresh_nonce,
                            )
                            .await;
                            composer_status.set(None);
                        }
                        Err(err) => {
                            composer_error.set(Some(app_server::user_facing_error_message(err)));
                            composer_status.set(None);
                        }
                    }
                });
            },
        }
    }
}

fn optional_string(value: String) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn app_notice(
    composer_error: Option<&str>,
    thread_error: Option<&str>,
    list_error: Option<&str>,
    composer_status: Option<&str>,
    thread_status: Option<&str>,
) -> Option<AppNotice> {
    if let Some(message) = composer_error
        .or(thread_error)
        .or_else(|| thread_status.filter(|status| *status == "system error"))
    {
        return Some(AppNotice {
            message: message.to_string(),
            tone: AppNoticeTone::Error,
        });
    }

    if let Some(message) =
        composer_status.filter(|status| !stale_streaming_status(status, thread_status))
    {
        return Some(AppNotice {
            message: message.to_string(),
            tone: AppNoticeTone::Info,
        });
    }

    list_error.map(|message| AppNotice {
        message: message.to_string(),
        tone: AppNoticeTone::Info,
    })
}

fn stale_streaming_status(status: &str, thread_status: Option<&str>) -> bool {
    status == "Streaming response..." && matches!(thread_status, Some("idle" | "system error"))
}

fn live_snapshot_for_selected(
    snapshot: Option<&LiveThreadSnapshot>,
    selected_thread_id: Option<&str>,
) -> Option<(
    Option<String>,
    Vec<Turn>,
    Option<String>,
    Option<String>,
    Option<String>,
)> {
    let snapshot = snapshot?;
    if Some(snapshot.thread_id.as_str()) != selected_thread_id {
        return None;
    }
    Some((
        snapshot.title.clone(),
        snapshot.turns.clone(),
        snapshot.error.clone(),
        snapshot.status.clone(),
        snapshot.cwd.clone(),
    ))
}

async fn refresh_live_thread_snapshot(
    thread_id: &str,
    snapshot: &mut Signal<Option<LiveThreadSnapshot>>,
) {
    match app_server::read_thread(thread_id.to_string()).await {
        Ok(thread) => snapshot.set(Some(LiveThreadSnapshot {
            thread_id: thread_id.to_string(),
            title: thread.title,
            turns: thread.turns,
            error: thread.error,
            status: thread.status,
            cwd: thread.cwd,
        })),
        Err(err) => snapshot.set(Some(LiveThreadSnapshot {
            thread_id: thread_id.to_string(),
            title: None,
            turns: Vec::new(),
            error: Some(app_server::user_facing_error_message(err)),
            status: None,
            cwd: None,
        })),
    }
}

fn choose_default_model(models: &[ModelSummary]) -> Option<String> {
    models
        .iter()
        .find(|model| components::composer::model_request_value(model) == DEFAULT_MODEL)
        .or_else(|| models.iter().find(|model| model.is_default))
        .or_else(|| models.first())
        .map(|model| components::composer::model_request_value(model).to_string())
        .filter(|model| !model.trim().is_empty())
        .or_else(|| Some(DEFAULT_MODEL.to_string()))
}

fn fallback_models() -> Vec<ModelSummary> {
    vec![ModelSummary {
        id: DEFAULT_MODEL.to_string(),
        model: DEFAULT_MODEL.to_string(),
        display_name: DEFAULT_MODEL.to_string(),
        is_default: true,
        default_reasoning_effort: None,
        supported_reasoning_efforts: vec![
            "low".to_string(),
            "medium".to_string(),
            "high".to_string(),
        ],
    }]
}

fn bump_refresh(mut refresh_nonce: Signal<u64>) {
    let next = { *refresh_nonce.peek() }.saturating_add(1);
    refresh_nonce.set(next);
}

trait ThreadResourceRefresh {
    fn refresh_thread(&mut self);
}

impl<T: 'static> ThreadResourceRefresh for Resource<T> {
    fn refresh_thread(&mut self) {
        self.restart();
    }
}

fn restart_thread_resource(thread_resource: &mut impl ThreadResourceRefresh) {
    thread_resource.refresh_thread();
}

fn refresh_thread_resource(
    thread_resource: &mut impl ThreadResourceRefresh,
    refresh_nonce: Signal<u64>,
) {
    bump_refresh(refresh_nonce);
    restart_thread_resource(thread_resource);
}

async fn refresh_for_live_turn<T: 'static>(
    thread_id: Option<&str>,
    live_thread_snapshot: &mut Signal<Option<LiveThreadSnapshot>>,
    thread_resource: &mut Resource<T>,
    refresh_nonce: Signal<u64>,
) {
    let thread_id = thread_id.map(str::to_string);
    for tick in 0..90 {
        sleep_ms(if tick < 20 { 500 } else { 1_000 }).await;
        if let Some(thread_id) = thread_id.as_deref() {
            refresh_live_thread_snapshot(thread_id, live_thread_snapshot).await;
        }
        refresh_thread_resource(thread_resource, refresh_nonce);
    }
}

#[cfg(target_arch = "wasm32")]
async fn sleep_ms(ms: u64) {
    gloo_timers::future::TimeoutFuture::new(ms as u32).await;
}

#[cfg(not(target_arch = "wasm32"))]
async fn sleep_ms(ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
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
fn load_selected_model() -> String {
    let Some(window) = web_sys::window() else {
        return DEFAULT_MODEL.to_string();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return DEFAULT_MODEL.to_string();
    };
    storage
        .get_item(SELECTED_MODEL_STORAGE_KEY)
        .ok()
        .flatten()
        .filter(|model| !model.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_MODEL.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn load_selected_model() -> String {
    DEFAULT_MODEL.to_string()
}

#[cfg(target_arch = "wasm32")]
fn save_selected_model(model: &str) {
    let model = model.trim();
    if model.is_empty() {
        return;
    }
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item(SELECTED_MODEL_STORAGE_KEY, model);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn save_selected_model(_model: &str) {}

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
    crate::platform::focus_prompt();
}

#[cfg(not(target_arch = "wasm32"))]
fn push_thread_id_to_url(_thread_id: Option<&str>) {}

fn choose_selected_thread_id(
    initial_thread_id: Option<String>,
    cached_threads: &[ConversationSummary],
    thread_list: Option<&[ConversationSummary]>,
) -> Option<String> {
    if let Some(thread_list) = thread_list {
        if let Some(initial_thread_id) = initial_thread_id {
            if thread_list
                .iter()
                .any(|thread| thread.id == initial_thread_id)
            {
                return Some(initial_thread_id);
            }
        }
        return thread_list.first().map(|thread| thread.id.clone());
    }
    initial_thread_id.or_else(|| cached_threads.first().map(|thread| thread.id.clone()))
}

#[cfg(test)]
mod hooks_test;
#[cfg(test)]
#[path = "main_test.rs"]
mod main_test;
#[cfg(test)]
mod perf_test;
