mod app_server;
mod components;
mod duration;
mod hooks;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod native_scroll;
mod platform;
mod render;
mod state;
mod submit_routing;
mod thread_notifications;
mod types;

use base64::Engine as _;
use components::{composer::SelectChoice, shell::AppNotice};
use dioxus::prelude::*;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
use dioxus_native::{Config, LogicalSize, WindowAttributes};
use std::collections::{BTreeMap, BTreeSet};
pub(crate) use thread_notifications::{
    apply_live_thread_list_frames, conversation_title_from_name_or_preview,
    conversations_for_sidebar, filter_conversations_for_search,
    live_thread_list_frame_applies_locally,
};
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
use tracing_subscriber::EnvFilter;
use types::{
    user_input_text, ConversationSummary, ModelSummary, PendingRequestAction, ThreadItem, Turn,
    UserInput,
};

const APP_STYLESHEET: &str = include_str!("../public/tailwind.generated.css");
const DEFAULT_MODEL: &str = "opencode-zen/big-pickle";
const NEW_CHAT_THREAD_ID: &str = "new-chat";
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const SELECTED_MODEL_STORAGE_KEY: &str = "codex-fast-ui.selected-model";
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const RECENT_MODELS_STORAGE_KEY: &str = "codex-fast-ui.recent-models";
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const SELECTED_EFFORT_STORAGE_KEY: &str = "codex-fast-ui.selected-effort";
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const THREAD_CACHE_STORAGE_KEY: &str = "codex-fast-ui.conversations.v2";
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const LEGACY_THREAD_CACHE_STORAGE_KEY: &str = "codex-fast-ui.conversations";
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const THREAD_PROJECT_ASSIGNMENTS_STORAGE_KEY: &str = "codex-fast-ui.thread-project-assignments.v1";
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const MAX_THREAD_CACHE_ENTRIES: usize = 120;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const MAX_THREAD_CACHE_ID_CHARS: usize = 128;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const MAX_THREAD_CACHE_TITLE_CHARS: usize = 160;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const MAX_THREAD_CACHE_PREVIEW_CHARS: usize = 240;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const MAX_THREAD_CACHE_CWD_CHARS: usize = 512;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const MAX_THREAD_CACHE_STATUS_CHARS: usize = 64;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const MAX_THREAD_CACHE_STORAGE_BYTES: usize = 32 * 1024;
const MAX_THREAD_PROJECT_ASSIGNMENTS: usize = 500;
const MAX_RECENT_MODELS: usize = 4;
const MAX_RECENT_MODEL_CHARS: usize = 128;
const DEFAULT_EFFORT: &str = "medium";

#[derive(Clone, Debug, PartialEq)]
struct LiveThreadSnapshot {
    thread_id: String,
    title: Option<String>,
    turns: Vec<Turn>,
    error: Option<String>,
    status: Option<String>,
    cwd: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct InitialRoute {
    thread_id: Option<String>,
    replay: Option<ReplayRoute>,
}

#[derive(Clone, Debug, PartialEq)]
struct ReplayRoute {
    name: String,
    speed: f64,
    error: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct LocalLifecycleNotice {
    thread_id: String,
    item: ThreadItem,
}

#[derive(Clone, Debug, PartialEq)]
struct ThreadCacheDecode {
    conversations: Vec<ConversationSummary>,
    action: ThreadCacheStorageAction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ThreadCacheStorageAction {
    Keep,
    Rewrite(String),
    Remove,
}

type ThreadResourcePayload = (
    Option<String>,
    Option<String>,
    Vec<Turn>,
    Option<String>,
    Option<String>,
    Option<String>,
);

type LoadedThreadPayload = (
    Option<String>,
    Vec<Turn>,
    Option<String>,
    Option<String>,
    Option<String>,
);

type SubmitSnapshotSeed = (Option<String>, Vec<Turn>, Option<String>, Option<String>);

fn main() {
    init_logging();
    tracing::info!(
        native = cfg!(all(feature = "native", not(target_arch = "wasm32"))),
        server = cfg!(feature = "server"),
        "starting codex-fast-ui"
    );

    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    {
        let window_title = std::env::var("CODEX_FAST_UI_WINDOW_TITLE")
            .unwrap_or_else(|_| "codex-fast-ui".to_string());
        dioxus_native::launch_cfg(
            app,
            vec![],
            vec![Box::new(
                Config::new().with_window_attributes(
                    WindowAttributes::default()
                        .with_title(window_title)
                        .with_surface_size(LogicalSize::new(1280.0, 800.0)),
                ),
            )],
        );
    }

    #[cfg(not(feature = "native"))]
    dioxus::launch(app);
}

fn init_logging() {
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    {
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"));
        let _ = tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_target(false)
            .with_thread_ids(true)
            .with_thread_names(true)
            .with_file(true)
            .with_line_number(true)
            .compact()
            .try_init();
    }

    #[cfg(target_arch = "wasm32")]
    {
        std::panic::set_hook(Box::new(|panic_info| {
            web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&format!(
                "panic: {panic_info}"
            )));
        }));
        let config = tracing_wasm::WASMLayerConfigBuilder::new()
            .set_console_config(tracing_wasm::ConsoleConfig::ReportWithoutConsoleColor)
            .set_max_level(tracing::Level::DEBUG)
            .set_report_logs_in_timings(true)
            .build();
        tracing_wasm::set_as_global_default_with_config(config);
    }
}

fn app() -> Element {
    rsx! {
        document::Style { "{APP_STYLESHEET}" }
        SuspenseBoundary {
            fallback: move |_| rsx! {
                div { class: "flex items-center justify-center h-screen bg-page",
                    div { class: "text-sm text-muted", "Loading session..." }
                }
            },
            Router::<Route> { }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Routable)]
enum Route {
    #[route("/")]
    Home {},
    #[route("/c/:thread_id")]
    Thread { thread_id: String },
    #[route("/replay")]
    ReplayRoot {},
    #[route("/replay/:name")]
    Replay { name: String },
    #[route("/replay/:name/:..extra")]
    ReplayMalformed { name: String, extra: Vec<String> },
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

#[component]
fn Home() -> Element {
    rsx! { AppContent { } }
}

#[component]
fn Thread(thread_id: String) -> Element {
    let _ = thread_id;
    rsx! { AppContent { } }
}

#[component]
fn ReplayRoot() -> Element {
    rsx! { AppContent { } }
}

#[component]
fn Replay(name: String) -> Element {
    let _ = name;
    rsx! { AppContent { } }
}

#[component]
fn ReplayMalformed(name: String, extra: Vec<String>) -> Element {
    let _ = (name, extra);
    rsx! { AppContent { } }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    let _ = segments;
    rsx! { AppContent { } }
}

#[component]
fn AppContent() -> Element {
    let models = use_resource(app_server::list_models);
    let cached_threads = use_signal(Vec::<ConversationSummary>::new);
    let mut thread_cache_loaded = use_signal(|| false);
    let initial_route = initial_route_from_url();
    let replay_route = initial_route.replay.clone();
    let initial_thread_id = replay_route
        .as_ref()
        .map(|replay| replay_thread_id(&replay.name))
        .or(initial_route.thread_id.clone());
    let mut selected_thread_id = use_signal(|| initial_thread_id.clone());
    let mut sidebar_search_query = use_signal(String::new);
    let mut mobile_sidebar_open = use_signal(|| false);
    let mut thread_project_assignments = use_signal(BTreeMap::<String, String>::new);
    let mut project_assignments_loaded = use_signal(|| false);
    let mut new_chat_active = use_signal(|| false);
    let mut selected_new_chat_cwd = use_signal(|| None::<String>);
    let mut selected_model = use_signal(|| DEFAULT_MODEL.to_string());
    let mut recent_models = use_signal(Vec::<String>::new);
    let mut selected_effort = use_signal(|| DEFAULT_EFFORT.to_string());
    let mut browser_preferences_loaded = use_signal(|| false);
    let mut composer_status = use_signal(|| None::<String>);
    let mut composer_error = use_signal(|| None::<String>);
    let mut composer_drafts = use_signal(BTreeMap::<String, String>::new);
    let live_thread_snapshot = use_signal(|| None::<LiveThreadSnapshot>);
    let local_lifecycle_notices = use_signal(Vec::<LocalLifecycleNotice>::new);
    let mut protected_thread_id = use_signal(|| None::<String>);
    let sending_prompt = use_signal(|| false);
    let refresh_nonce = use_signal(|| 0_u64);
    let sidebar_search_for_resource = sidebar_search_query;
    let threads = use_resource(move || {
        let search_term = optional_string(sidebar_search_for_resource());
        async move { app_server::list_threads(search_term).await }
    });
    let selected_id_for_resource = selected_thread_id;
    let new_chat_for_resource = new_chat_active;
    let replay_for_resource = replay_route.clone();
    let thread = use_resource(move || {
        let replay_for_resource = replay_for_resource.clone();
        async move {
            let _refresh = refresh_nonce();
            let selected_id = selected_id_for_resource();
            match selected_id {
                Some(id)
                    if replay_for_resource
                        .as_ref()
                        .is_some_and(|replay| id == replay_thread_id(&replay.name)) =>
                {
                    Ok((
                        Some(id),
                        replay_for_resource
                            .as_ref()
                            .map(|replay| replay_title(&replay.name)),
                        Vec::new(),
                        None,
                        Some("idle".to_string()),
                        None,
                    ))
                }
                Some(id) if id == NEW_CHAT_THREAD_ID || new_chat_for_resource() => Ok((
                    Some(NEW_CHAT_THREAD_ID.to_string()),
                    Some("New chat".to_string()),
                    Vec::new(),
                    None,
                    Some("idle".to_string()),
                    None,
                )),
                Some(id) => app_server::read_thread(id.clone()).await.map(|thread| {
                    (
                        Some(id),
                        thread.title,
                        thread.turns,
                        thread.error,
                        thread.status,
                        thread.cwd,
                    )
                }),
                None if new_chat_for_resource() => Ok((
                    None,
                    Some("New chat".to_string()),
                    Vec::new(),
                    None,
                    Some("idle".to_string()),
                    None,
                )),
                None => state::load_session_file()
                    .await
                    .map(|turns| {
                        (
                            None,
                            Some("Local fixture".to_string()),
                            turns,
                            None,
                            None,
                            None,
                        )
                    })
                    .map_err(ServerFnError::new),
            }
        }
    });

    let thread_list = threads.read().clone();
    let thread_result = thread.read().clone();
    let model_result = models.read().clone();

    use_effect(move || {
        if project_assignments_loaded() {
            return;
        }
        thread_project_assignments.set(load_thread_project_assignments());
        project_assignments_loaded.set(true);
    });

    use_effect({
        let mut cached_threads = cached_threads;
        move || {
            if thread_cache_loaded() {
                return;
            }
            match threads.read().as_ref() {
                Some(Ok(list)) if list.error.is_none() => {
                    thread_cache_loaded.set(true);
                    return;
                }
                Some(Ok(_)) | Some(Err(_)) => {}
                None => return,
            }
            thread_cache_loaded.set(true);
            let conversations = load_thread_cache();
            if !conversations.is_empty() {
                cached_threads.set(conversations);
            }
        }
    });

    use_effect(move || {
        if browser_preferences_loaded() {
            return;
        }
        selected_model.set(load_selected_model());
        recent_models.set(load_recent_models());
        selected_effort.set(load_selected_effort());
        browser_preferences_loaded.set(true);
    });

    let url_thread_id_synced = use_signal(|| false);
    use_effect({
        let selected_thread_id = selected_thread_id;
        let new_chat_active = new_chat_active;
        let replay_route = replay_route.clone();
        move || {
            if replay_route.is_some() {
                return;
            }
            sync_current_url_thread_id_once(
                url_thread_id_synced,
                selected_thread_id,
                new_chat_active,
            );
        }
    });

    use_effect({
        let mut cached_threads = cached_threads;
        let mut selected_thread_id = selected_thread_id;
        move || {
            let thread_list = threads.read().clone();
            let current_selection = { selected_thread_id.peek().clone() };
            let protected_selection = protected_thread_id
                .peek()
                .as_deref()
                .is_some_and(|thread_id| Some(thread_id) == current_selection.as_deref());
            let searching_sidebar = !sidebar_search_query.peek().trim().is_empty();
            let cached_threads_snapshot = { cached_threads.peek().clone() };
            let thread_list_snapshot = thread_list
                .as_ref()
                .and_then(|result| result.as_ref().ok())
                .map(|response| response.conversations.as_slice());
            let should_select = should_auto_select_thread(
                current_selection.as_deref(),
                new_chat_active(),
                protected_selection,
                searching_sidebar,
                thread_list_snapshot,
            );
            if should_select {
                if let Some(thread_id) = choose_selected_thread_id(
                    current_selection.or_else(|| initial_thread_id.clone()),
                    &cached_threads_snapshot,
                    thread_list_snapshot,
                ) {
                    selected_thread_id.set(Some(thread_id));
                    new_chat_active.set(false);
                }
            }

            if let Some(Ok(list)) = &thread_list {
                let conversations = sanitize_thread_cache(&list.conversations);
                if protected_thread_is_listed(protected_thread_id.peek().as_deref(), &conversations)
                {
                    protected_thread_id.set(None);
                }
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
        let replay_route = replay_route.clone();
        move || {
            if replay_route.is_some() {
                return;
            }
            push_thread_id_to_url(selected_thread_id.read().as_deref());
        }
    });

    let mut replay_started = use_signal(|| false);
    use_effect({
        let replay_route = replay_route.clone();
        let mut selected_thread_id = selected_thread_id;
        let mut new_chat_active = new_chat_active;
        let mut live_thread_snapshot = live_thread_snapshot;
        let mut composer_status = composer_status;
        let mut composer_error = composer_error;
        move || {
            if replay_started() {
                return;
            }
            let Some(replay) = replay_route.clone() else {
                return;
            };
            replay_started.set(true);
            let thread_id = replay_thread_id(&replay.name);
            selected_thread_id.set(Some(thread_id.clone()));
            new_chat_active.set(false);
            seed_live_thread_snapshot(
                &thread_id,
                &mut live_thread_snapshot,
                Some(replay_title(&replay.name)),
                Vec::new(),
                None,
                Some("idle".to_string()),
                None,
            );
            spawn(async move {
                composer_error.set(None);
                if let Some(error) = replay.error.clone() {
                    set_live_thread_snapshot_error(
                        &thread_id,
                        &mut live_thread_snapshot,
                        error.clone(),
                    );
                    composer_error.set(Some(error));
                    return;
                }
                composer_status.set(Some(format!("Playing replay: {}", replay.name)));
                match play_replay_route(&replay, &thread_id, &mut live_thread_snapshot).await {
                    Ok(()) => composer_status.set(None),
                    Err(error) => {
                        set_live_thread_snapshot_error(
                            &thread_id,
                            &mut live_thread_snapshot,
                            error.clone(),
                        );
                        composer_error.set(Some(error));
                        composer_status.set(None);
                    }
                }
            });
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
            if !browser_preferences_loaded() {
                return;
            }
            save_selected_model(&selected_model.read());
        }
    });

    use_effect({
        let recent_models = recent_models;
        move || {
            if !browser_preferences_loaded() {
                return;
            }
            save_recent_models(recent_models.read().as_slice());
        }
    });

    use_effect({
        let mut selected_effort = selected_effort;
        move || {
            if !browser_preferences_loaded() {
                return;
            }
            if selected_effort.peek().trim().is_empty() {
                selected_effort.set(DEFAULT_EFFORT.to_string());
                return;
            }
            save_selected_effort(&selected_effort.read());
        }
    });

    let cached_threads_snapshot = cached_threads.read().clone();
    let source_conversations: Vec<ConversationSummary> = match &thread_list {
        Some(Ok(list)) => conversations_for_sidebar(
            Some(list),
            &cached_threads_snapshot,
            sidebar_search_query.read().as_str(),
        ),
        _ => filter_conversations_for_search(
            &cached_threads_snapshot,
            sidebar_search_query.read().as_str(),
        ),
    };
    let project_assignments_snapshot = thread_project_assignments.read().clone();
    let conversations =
        apply_project_assignments(source_conversations, &project_assignments_snapshot);
    let selected_id = selected_thread_id.read().clone();
    let loaded_thread = if new_chat_active()
        && (selected_id.is_none() || selected_id.as_deref() == Some(NEW_CHAT_THREAD_ID))
    {
        (
            Some("New chat".to_string()),
            Vec::new(),
            None,
            Some("idle".to_string()),
            None,
        )
    } else {
        live_snapshot_for_selected(live_thread_snapshot.read().as_ref(), selected_id.as_deref())
            .unwrap_or_else(|| match thread_result {
                Some(Ok(payload)) if thread_resource_matches(&payload, selected_id.as_deref()) => {
                    let (_, title, turns, error, status, cwd) = payload;
                    (title, turns, error, status, cwd)
                }
                Some(Ok(_)) => (None, Vec::new(), None, None, None),
                Some(Err(err)) => (
                    None,
                    Vec::new(),
                    Some(app_server::user_facing_error_message(err)),
                    None,
                    None,
                ),
                None => (None, Vec::new(), None, None, None),
            })
    };
    let (title, server_turns, error, thread_status, thread_cwd) = loaded_thread;
    let turns = append_local_lifecycle_notices(
        server_turns,
        selected_id.as_deref(),
        local_lifecycle_notices.read().as_slice(),
    );
    let list_error = match threads.read().as_ref() {
        Some(Ok(list)) => list.error.clone(),
        Some(Err(err)) => Some(app_server::user_facing_error_message(err)),
        _ => None,
    };
    let list_loading = thread_list.is_none();
    let (model_list, model_error): (Vec<ModelSummary>, Option<String>) = match model_result {
        Some(Ok(response)) => (response.models, response.error),
        Some(Err(err)) => (
            fallback_models(),
            Some(app_server::user_facing_error_message(err)),
        ),
        None => (fallback_models(), None),
    };
    let project_choices = project_choices_from_conversations(&conversations);
    let selected_project_cwd =
        default_new_chat_cwd(selected_new_chat_cwd.read().as_deref(), &project_choices);
    let composer_status_value = composer_status.read().clone();
    let composer_error_value = composer_error
        .read()
        .clone()
        .or(model_error)
        .or_else(|| error.clone())
        .or_else(|| list_error.clone());
    let notice = top_app_notice();
    let current_cwd = selected_thread_id
        .read()
        .as_ref()
        .and_then(|selected_id| {
            conversations
                .iter()
                .find(|conversation| &conversation.id == selected_id)
                .map(|conversation| conversation.cwd.clone())
        })
        .or(thread_cwd.clone());
    let stop_turn = components::shell::stop_turn_action(
        selected_id.as_deref(),
        &turns,
        thread_status.as_deref(),
    );
    let composer_draft_key_value = composer_draft_key(
        selected_id.as_deref(),
        new_chat_active(),
        selected_project_cwd.as_deref(),
        current_cwd.as_deref(),
    );
    let composer_prompt_value = composer_drafts
        .read()
        .get(&composer_draft_key_value)
        .cloned()
        .unwrap_or_default();
    let submit_snapshot_seed = (
        title.clone(),
        turns.clone(),
        thread_status.clone(),
        thread_cwd.clone(),
    );
    let prompt_change_draft_key = composer_draft_key_value.clone();
    let submit_draft_key = composer_draft_key_value.clone();

    rsx! {
        components::shell::AppShell {
            turns,
            title,
            error,
            conversations,
            selected_thread_id: selected_thread_id.read().clone(),
            list_error,
            list_loading,
            sidebar_search_query: sidebar_search_query.read().clone(),
            models: model_list,
            selected_model: selected_model.read().clone(),
            recent_models: recent_models.read().clone(),
            selected_effort: selected_effort.read().clone(),
            composer_prompt: composer_prompt_value,
            thread_status,
            stop_turn: stop_turn.clone(),
            composer_status: composer_status_value,
            composer_error: composer_error_value,
            notice,
            pending_requests: Vec::new(),
            sending: sending_prompt(),
            new_chat_active: new_chat_active(),
            project_choices: project_choices.clone(),
            selected_project_cwd: selected_project_cwd.clone(),
            on_new_chat: move |project_cwd: Option<String>| {
                tracing::debug!(url = ?current_browser_url(), "ui new chat selected");
                composer_error.set(None);
                composer_status.set(None);
                protected_thread_id.set(None);
                selected_new_chat_cwd.set(project_cwd.or_else(|| selected_project_cwd.clone()));
                new_chat_active.set(true);
                selected_thread_id.set(Some(NEW_CHAT_THREAD_ID.to_string()));
                bump_refresh(refresh_nonce);
            },
            on_select_thread: move |thread_id: String| {
                composer_error.set(None);
                composer_status.set(None);
                protected_thread_id.set(None);
                new_chat_active.set(false);
                selected_thread_id.set(Some(thread_id));
            },
            on_archive_thread: move |thread_id: String| {
                let mut selected_thread_id = selected_thread_id;
                let mut new_chat_active = new_chat_active;
                let mut protected_thread_id = protected_thread_id;
                let mut cached_threads = cached_threads;
                let mut threads_resource = threads;
                let mut composer_status = composer_status;
                let mut composer_error = composer_error;
                spawn(async move {
                    composer_error.set(None);
                    composer_status.set(Some("Archiving chat...".to_string()));
                    match app_server::archive_thread(thread_id.clone()).await {
                        Ok(response) if response.error.is_none() => {
                            remove_conversation_from_cache(&thread_id, &mut cached_threads);
                            if selected_thread_id.peek().as_deref() == Some(thread_id.as_str()) {
                                protected_thread_id.set(None);
                                new_chat_active.set(false);
                                selected_thread_id.set(None);
                            }
                            threads_resource.restart();
                            composer_status.set(Some("Archived chat.".to_string()));
                        }
                        Ok(response) => {
                            composer_error.set(response.error);
                            composer_status.set(None);
                        }
                        Err(err) => {
                            composer_error.set(Some(app_server::user_facing_error_message(err)));
                            composer_status.set(None);
                        }
                    }
                });
            },
            on_rename_thread: move |(thread_id, name): (String, String)| {
                let mut cached_threads = cached_threads;
                let mut threads_resource = threads;
                let refresh_nonce = refresh_nonce;
                let mut composer_status = composer_status;
                let mut composer_error = composer_error;
                spawn(async move {
                    composer_error.set(None);
                    composer_status.set(Some("Renaming chat...".to_string()));
                    match app_server::rename_thread(thread_id.clone(), name.clone()).await {
                        Ok(response) if response.error.is_none() => {
                            rename_conversation_in_cache(&thread_id, &name, &mut cached_threads);
                            threads_resource.restart();
                            bump_refresh(refresh_nonce);
                            composer_status.set(Some("Renamed chat.".to_string()));
                        }
                        Ok(response) => {
                            composer_error.set(response.error);
                            composer_status.set(None);
                        }
                        Err(err) => {
                            composer_error.set(Some(app_server::user_facing_error_message(err)));
                            composer_status.set(None);
                        }
                    }
                });
            },
            on_move_thread: move |(thread_id, project_cwd): (String, String)| {
                if project_cwd.trim().is_empty() {
                    return;
                }
                let mut assignments = thread_project_assignments;
                let mut composer_status = composer_status;
                let mut next = assignments.read().clone();
                next.insert(thread_id, project_cwd);
                next = sanitize_thread_project_assignments(&next);
                save_thread_project_assignments(&next);
                assignments.set(next);
                composer_status.set(Some("Moved chat to project.".to_string()));
            },
            on_sidebar_search: move |search_query: String| {
                sidebar_search_query.set(search_query);
            },
            on_retry_thread_list: move |_| {
                let mut threads_resource = threads;
                threads_resource.restart();
            },
            on_select_project: move |cwd: String| {
                selected_new_chat_cwd.set(optional_string(cwd));
            },
            on_select_model: move |model: String| {
                let previous_model = selected_model.read().clone();
                selected_model.set(model.clone());
                let next_recent_models = {
                    let current_recent_models = recent_models.read();
                    remember_recent_model(current_recent_models.as_slice(), &model)
                };
                recent_models.set(next_recent_models);
                if !model.trim().is_empty() && model != previous_model {
                    append_local_lifecycle_notice(
                        local_lifecycle_notices,
                        selected_thread_id.read().clone(),
                        format!("Model changed to {model}"),
                    );
                }
            },
            on_select_effort: move |effort: String| {
                let next_effort = default_effort_if_empty(effort);
                let previous_effort = default_effort_if_empty(selected_effort.read().clone());
                selected_effort.set(next_effort.clone());
                if next_effort != previous_effort {
                    append_local_lifecycle_notice(
                        local_lifecycle_notices,
                        selected_thread_id.read().clone(),
                        format!(
                            "Reasoning effort changed to {}",
                            components::composer::selected_effort_label(&next_effort)
                        ),
                    );
                }
            },
            on_composer_prompt_change: move |prompt: String| {
                set_composer_draft(&mut composer_drafts, prompt_change_draft_key.clone(), prompt);
            },
            on_stop_turn: move |action: components::shell::StopTurnAction| {
                let mut composer_status = composer_status;
                let mut composer_error = composer_error;
                let mut live_thread_snapshot = live_thread_snapshot;
                let mut cached_threads = cached_threads;
                let mut threads_resource = threads;
                spawn(async move {
                    composer_error.set(None);
                    composer_status.set(Some("Stopping response...".to_string()));
                    match app_server::interrupt_turn(action.thread_id.clone(), action.turn_id).await {
                        Ok(response) if response.error.is_none() => {
                            refresh_live_thread_snapshot(
                                &action.thread_id,
                                &mut live_thread_snapshot,
                            )
                            .await;
                            if let Some(error) = refresh_for_live_turn(
                                Some(action.thread_id.as_str()),
                                &mut live_thread_snapshot,
                                &mut cached_threads,
                            )
                            .await
                            {
                                composer_error.set(Some(error));
                            }
                            threads_resource.restart();
                            composer_status.set(None);
                        }
                        Ok(response) => {
                            composer_error.set(response.error);
                            composer_status.set(None);
                        }
                        Err(err) => {
                            composer_error.set(Some(app_server::user_facing_error_message(err)));
                            composer_status.set(None);
                        }
                    }
                });
            },
            on_submit_prompt: move |submission: components::composer::PromptSubmission| {
                set_composer_draft(
                    &mut composer_drafts,
                    submit_draft_key.clone(),
                    String::new(),
                );
                let client_request_id = next_client_request_id();
                let selected_thread_id_snapshot = selected_thread_id.read().clone();
                let new_chat_active_snapshot = new_chat_active();
                let selected_new_chat_cwd_snapshot = selected_new_chat_cwd.read().clone();
                let submitted_prompt = submission.prompt.clone();
                let submitted_attachments = submission.attachments.clone();
                let active_turn_action = stop_turn.clone();
                let seed_snapshot = submit_snapshot_seed.clone();
                let submit_thread_id = thread_id_for_submit(
                    selected_thread_id_snapshot.clone(),
                    new_chat_active_snapshot,
                );
                let submit_request = app_server::PromptSubmitRequest {
                    thread_id: submit_thread_id,
                    client_request_id: Some(client_request_id.clone()),
                    prompt: submitted_prompt.clone(),
                    attachments: submitted_attachments.clone(),
                    model: optional_string(selected_model.read().clone()),
                    effort: optional_string(default_effort_if_empty(selected_effort.read().clone())),
                    cwd: cwd_for_prompt_submit(
                        selected_thread_id_snapshot.as_deref(),
                        new_chat_active_snapshot,
                        current_cwd.as_deref(),
                        selected_new_chat_cwd_snapshot.as_deref(),
                    ),
                };
                let submitting_new_thread = submit_request.thread_id.is_none();
                if let Some(request) = steer_request_for_submission(
                    active_turn_action.as_ref(),
                    new_chat_active_snapshot,
                    &submitted_prompt,
                    &submitted_attachments,
                    Some(client_request_id.clone()),
                ) {
                    let active_thread_id = request.thread_id.clone();
                    tracing::debug!(
                        client_request_id = %client_request_id,
                        thread_id = %request.thread_id,
                        expected_turn_id = %request.expected_turn_id,
                        prompt_len = request.prompt.trim().len(),
                        attachments = request.attachments.len(),
                        "ui steer active turn"
                    );
                    let selected_thread_id = selected_thread_id;
                    let mut threads_resource = threads;
                    let mut live_thread_snapshot = live_thread_snapshot;
                    let new_chat_active = new_chat_active;
                    let protected_thread_id = protected_thread_id;
                    let mut cached_threads = cached_threads;
                    let mut composer_status = composer_status;
                    let mut composer_error = composer_error;
                    let mut sending_prompt = sending_prompt;
                    spawn(async move {
                        composer_error.set(None);
                        composer_status.set(Some("Steering response...".to_string()));
                        sending_prompt.set(true);
                        let mut request = request;
                        let mut retried_after_turn_mismatch = false;
                        loop {
                            match app_server::steer_turn(request.clone()).await {
                                Ok(response) => {
                                    if let Some(error) = response.error {
                                        match active_turn_steer_race(&error) {
                                            Some(ActiveTurnSteerRace::Missing) => {
                                                sending_prompt.set(false);
                                                composer_status
                                                    .set(Some("Submitting...".to_string()));
                                                match app_server::submit_prompt(
                                                    submit_request.clone(),
                                                )
                                                .await
                                                {
                                                    Ok(response) => {
                                                        finalize_submit_prompt_response(
                                                            response,
                                                            submitted_prompt.clone(),
                                                            submitted_attachments.clone(),
                                                            seed_snapshot.clone(),
                                                            submitting_new_thread,
                                                            selected_thread_id,
                                                            live_thread_snapshot,
                                                            new_chat_active,
                                                            protected_thread_id,
                                                            cached_threads,
                                                            composer_status,
                                                            composer_error,
                                                            || threads_resource.restart(),
                                                        )
                                                        .await;
                                                    }
                                                    Err(err) => {
                                                        composer_error.set(Some(
                                                            app_server::user_facing_error_message(
                                                                err,
                                                            ),
                                                        ));
                                                        composer_status.set(None);
                                                    }
                                                }
                                                return;
                                            }
                                            Some(ActiveTurnSteerRace::ExpectedTurnMismatch {
                                                actual_turn_id,
                                            }) if !retried_after_turn_mismatch
                                                && actual_turn_id != request.expected_turn_id =>
                                            {
                                                request.expected_turn_id = actual_turn_id;
                                                retried_after_turn_mismatch = true;
                                                continue;
                                            }
                                            _ => {
                                                sending_prompt.set(false);
                                                composer_error.set(Some(error));
                                                composer_status.set(None);
                                                return;
                                            }
                                        }
                                    }
                                   sending_prompt.set(false);
                                   if let Some(error) =
                                       app_server::error_message_from_frames(&response.pushed_frames)
                                   {
                                       refresh_live_thread_snapshot(
                                           &active_thread_id,
                                           &mut live_thread_snapshot,
                                       )
                                       .await;
                                       threads_resource.restart();
                                       composer_error.set(Some(error));
                                       composer_status.set(None);
                                       return;
                                    }
                                    // Steer rewinds the conversation server-side to the restore
                                    // point. Keep the local steering marker before the refresh so
                                    // lagging thread/read snapshots preserve the visible response.
                                    apply_steer_response_to_snapshot(
                                        &mut live_thread_snapshot,
                                        &request,
                                        &response,
                                    );
                                    refresh_live_thread_snapshot(
                                        &active_thread_id,
                                        &mut live_thread_snapshot,
                                    )
                                    .await;
                                    apply_live_thread_list_frames_to_signal(
                                        &mut cached_threads,
                                        &response.pushed_frames,
                                    );
                                    apply_live_stream_frames_to_signal(
                                        &active_thread_id,
                                        &mut live_thread_snapshot,
                                        &response.pushed_frames,
                                    );
                                    composer_status.set(Some("Streaming response...".to_string()));
                                    if let Some(error) = refresh_for_live_turn(
                                        Some(active_thread_id.as_str()),
                                        &mut live_thread_snapshot,
                                        &mut cached_threads,
                                    )
                                    .await
                                    {
                                        composer_error.set(Some(error));
                                    }
                                    threads_resource.restart();
                                    composer_status.set(None);
                                    return;
                                }
                                Err(err) => {
                                    sending_prompt.set(false);
                                    composer_error
                                        .set(Some(app_server::user_facing_error_message(err)));
                                    composer_status.set(None);
                                    return;
                                }
                            }
                        }
                    });
                    return;
                }
                let seed_snapshot = submit_snapshot_seed.clone();
                let submit_thread_id = thread_id_for_submit(
                    selected_thread_id_snapshot.clone(),
                    new_chat_active_snapshot,
                );
                tracing::debug!(
                    client_request_id = %client_request_id,
                    selected_thread_id = ?selected_thread_id_snapshot.as_deref(),
                    submit_thread_id = ?submit_thread_id.as_deref(),
                    new_chat_active = new_chat_active_snapshot,
                    url = ?current_browser_url(),
                    cwd = ?cwd_for_prompt_submit(
                        selected_thread_id_snapshot.as_deref(),
                        new_chat_active_snapshot,
                        current_cwd.as_deref(),
                        selected_new_chat_cwd_snapshot.as_deref(),
                    ).as_deref(),
                    model = ?optional_string(selected_model.read().clone()).as_deref(),
                    effort = ?optional_string(selected_effort.read().clone()).as_deref(),
                    prompt_len = submission.prompt.trim().len(),
                    attachments = submission.attachments.len(),
                    "ui submit prompt"
                );
                let request = submit_request;
                let mut selected_thread_id = selected_thread_id;
                let mut threads_resource = threads;
                let mut live_thread_snapshot = live_thread_snapshot;
                let mut new_chat_active = new_chat_active;
                let mut protected_thread_id = protected_thread_id;
                let mut cached_threads = cached_threads;
                let mut composer_status = composer_status;
                let mut composer_error = composer_error;
                let mut sending_prompt = sending_prompt;
                spawn(async move {
                    composer_error.set(None);
                    composer_status.set(Some("Submitting...".to_string()));
                    sending_prompt.set(true);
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
                                if submitting_new_thread {
                                    protected_thread_id.set(Some(thread_id.clone()));
                                    threads_resource.restart();
                                }
                                selected_thread_id.set(Some(thread_id.clone()));
                                new_chat_active.set(false);
                            }
                            if let Some(thread_id) = active_thread_id.as_deref() {
                                let (title, turns, status, cwd) = seed_snapshot.clone();
                                seed_live_thread_snapshot(
                                    thread_id,
                                    &mut live_thread_snapshot,
                                    title,
                                    turns,
                                    None,
                                    status,
                                    cwd,
                                );
                                apply_optimistic_user_turn_to_signal(
                                    thread_id,
                                    &mut live_thread_snapshot,
                                    response.turn_id.as_deref(),
                                    &submitted_prompt,
                                    &submitted_attachments,
                                );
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
                                apply_live_thread_list_frames_to_signal(
                                    &mut cached_threads,
                                    &response.pushed_frames,
                                );
                                apply_live_stream_frames_to_signal(
                                    thread_id,
                                    &mut live_thread_snapshot,
                                    &response.pushed_frames,
                                );
                            }
                            if let Some(error) =
                                app_server::error_message_from_frames(&response.pushed_frames)
                            {
                                if let Some(thread_id) = active_thread_id.as_deref() {
                                    refresh_live_thread_snapshot(
                                        thread_id,
                                        &mut live_thread_snapshot,
                                    )
                                    .await;
                                }
                                threads_resource.restart();
                                composer_error.set(Some(error));
                                composer_status.set(None);
                                return;
                            }
                            if stream_frames_end_turn(&response.pushed_frames) {
                                if let Some(thread_id) = active_thread_id.as_deref() {
                                    refresh_live_thread_snapshot(
                                        thread_id,
                                        &mut live_thread_snapshot,
                                    )
                                    .await;
                                }
                                threads_resource.restart();
                                composer_status.set(None);
                                return;
                            }
                            composer_status.set(Some("Streaming response...".to_string()));
                            if let Some(error) = refresh_for_live_turn(
                                active_thread_id.as_deref(),
                                &mut live_thread_snapshot,
                                &mut cached_threads,
                            )
                            .await
                            {
                                composer_error.set(Some(error));
                            }
                            threads_resource.restart();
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
                let mut live_thread_snapshot = live_thread_snapshot;
                let mut cached_threads = cached_threads;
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
                            if let Some(error) = refresh_for_live_turn(
                                active_thread_id.as_deref(),
                                &mut live_thread_snapshot,
                                &mut cached_threads,
                            )
                            .await
                            {
                                composer_error.set(Some(error));
                            }
                            composer_status.set(None);
                        }
                        Err(err) => {
                            composer_error.set(Some(app_server::user_facing_error_message(err)));
                            composer_status.set(None);
                        }
                    }
                });
            },
            mobile_sidebar_open: mobile_sidebar_open(),
            on_mobile_sidebar_open_change: move |open| mobile_sidebar_open.set(open),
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

fn project_choices_from_conversations(conversations: &[ConversationSummary]) -> Vec<SelectChoice> {
    let mut latest_by_cwd = BTreeMap::<String, i64>::new();
    for conversation in conversations {
        if conversation.cwd.trim().is_empty() {
            continue;
        }
        latest_by_cwd
            .entry(conversation.cwd.clone())
            .and_modify(|updated_at| *updated_at = (*updated_at).max(conversation.updated_at))
            .or_insert(conversation.updated_at);
    }

    let mut projects = latest_by_cwd.into_iter().collect::<Vec<_>>();
    projects.sort_by_key(|(_, updated_at)| std::cmp::Reverse(*updated_at));
    projects
        .into_iter()
        .map(|(cwd, _)| SelectChoice {
            label: components::sidebar::project_label(&cwd),
            value: cwd,
        })
        .collect()
}

fn default_new_chat_cwd(selected_cwd: Option<&str>, choices: &[SelectChoice]) -> Option<String> {
    selected_cwd
        .and_then(|cwd| {
            let cwd = cwd.trim();
            choices
                .iter()
                .any(|choice| choice.value == cwd)
                .then(|| cwd.to_string())
        })
        .or_else(|| choices.first().map(|choice| choice.value.clone()))
}

fn cwd_for_prompt_submit(
    selected_thread_id: Option<&str>,
    new_chat_active: bool,
    current_cwd: Option<&str>,
    selected_new_chat_cwd: Option<&str>,
) -> Option<String> {
    if new_chat_active || selected_thread_id == Some(NEW_CHAT_THREAD_ID) {
        selected_new_chat_cwd.and_then(|cwd| optional_string(cwd.to_string()))
    } else {
        current_cwd.and_then(|cwd| optional_string(cwd.to_string()))
    }
}

fn composer_draft_key(
    selected_thread_id: Option<&str>,
    new_chat_active: bool,
    selected_new_chat_cwd: Option<&str>,
    current_cwd: Option<&str>,
) -> String {
    if new_chat_active || selected_thread_id == Some(NEW_CHAT_THREAD_ID) {
        return selected_new_chat_cwd
            .or(current_cwd)
            .and_then(|cwd| optional_string(cwd.to_string()))
            .map(|cwd| format!("new-chat:{cwd}"))
            .unwrap_or_else(|| "new-chat".to_string());
    }

    selected_thread_id
        .and_then(|thread_id| optional_string(thread_id.to_string()))
        .map(|thread_id| format!("thread:{thread_id}"))
        .unwrap_or_else(|| "local-fixture".to_string())
}

fn set_composer_draft(drafts: &mut Signal<BTreeMap<String, String>>, key: String, prompt: String) {
    let mut next = drafts.peek().clone();
    if prompt.trim().is_empty() {
        next.remove(&key);
    } else {
        next.insert(key, prompt);
    }
    drafts.set(next);
}

fn remove_conversation_from_list(
    thread_id: &str,
    conversations: &mut Vec<ConversationSummary>,
) -> bool {
    let original_len = conversations.len();
    conversations.retain(|conversation| conversation.id != thread_id);
    conversations.len() != original_len
}

fn remove_conversation_from_cache(
    thread_id: &str,
    cached_threads: &mut Signal<Vec<ConversationSummary>>,
) -> bool {
    let mut conversations = cached_threads.peek().clone();
    let changed = remove_conversation_from_list(thread_id, &mut conversations);
    if changed {
        cached_threads.set(conversations);
    }
    changed
}

fn rename_conversation_in_list(
    thread_id: &str,
    name: &str,
    conversations: &mut [ConversationSummary],
) -> bool {
    let Some(conversation) = conversations
        .iter_mut()
        .find(|conversation| conversation.id == thread_id)
    else {
        return false;
    };
    if conversation.title == name {
        return false;
    }
    conversation.title = name.to_string();
    true
}

fn rename_conversation_in_cache(
    thread_id: &str,
    name: &str,
    cached_threads: &mut Signal<Vec<ConversationSummary>>,
) -> bool {
    let mut conversations = cached_threads.peek().clone();
    let changed = rename_conversation_in_list(thread_id, name, &mut conversations);
    if changed {
        cached_threads.set(conversations);
    }
    changed
}

fn apply_project_assignments(
    mut conversations: Vec<ConversationSummary>,
    assignments: &BTreeMap<String, String>,
) -> Vec<ConversationSummary> {
    for conversation in &mut conversations {
        if let Some(project_cwd) = assignments
            .get(&conversation.id)
            .map(String::as_str)
            .filter(|project_cwd| !project_cwd.trim().is_empty())
        {
            conversation.cwd = project_cwd.to_string();
        }
    }
    conversations
}

fn default_effort_if_empty(effort: String) -> String {
    if effort.trim().is_empty() {
        DEFAULT_EFFORT.to_string()
    } else {
        effort
    }
}

fn append_local_lifecycle_notice(
    mut notices: Signal<Vec<LocalLifecycleNotice>>,
    thread_id: Option<String>,
    text: String,
) {
    let Some(thread_id) = thread_id
        .filter(|thread_id| !thread_id.trim().is_empty() && thread_id != NEW_CHAT_THREAD_ID)
    else {
        return;
    };
    let mut next = notices.peek().clone();
    let id = format!("local-lifecycle-{}", next.len().saturating_add(1));
    next.push(LocalLifecycleNotice {
        thread_id,
        item: ThreadItem::LifecycleNotice { id, text },
    });
    notices.set(next);
}

fn append_local_lifecycle_notices(
    mut turns: Vec<Turn>,
    selected_thread_id: Option<&str>,
    notices: &[LocalLifecycleNotice],
) -> Vec<Turn> {
    let Some(selected_thread_id) =
        selected_thread_id.filter(|thread_id| *thread_id != NEW_CHAT_THREAD_ID)
    else {
        return turns;
    };
    let items = notices
        .iter()
        .filter(|notice| notice.thread_id == selected_thread_id)
        .map(|notice| notice.item.clone())
        .collect::<Vec<_>>();
    if !items.is_empty() {
        turns.push(Turn {
            user_message: None,
            user_inputs: Vec::new(),
            items,
            turn_id: Some("local-lifecycle".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        });
    }
    turns
}

fn thread_id_for_submit(
    selected_thread_id: Option<String>,
    new_chat_active: bool,
) -> Option<String> {
    if new_chat_active || selected_thread_id.as_deref() == Some(NEW_CHAT_THREAD_ID) {
        None
    } else {
        selected_thread_id
    }
}

fn steer_request_for_submission(
    active_turn: Option<&components::shell::StopTurnAction>,
    new_chat_active: bool,
    prompt: &str,
    attachments: &[UserInput],
    client_user_message_id: Option<String>,
) -> Option<app_server::TurnSteerRequest> {
    match submit_routing::active_submission_route(
        active_turn,
        new_chat_active,
        prompt,
        attachments,
        client_user_message_id,
        submit_routing::ActiveFollowUpMode::SteerNow,
    )? {
        submit_routing::ActiveSubmissionRoute::Steer(request) => Some(request),
        submit_routing::ActiveSubmissionRoute::Queue(_) => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ActiveTurnSteerRace {
    Missing,
    ExpectedTurnMismatch { actual_turn_id: String },
}

fn active_turn_steer_race(error: &str) -> Option<ActiveTurnSteerRace> {
    let message = error.strip_prefix("turn/steer failed: ")?;
    let message = message.rsplit_once(" (code ")?.0;
    if message == "no active turn to steer" {
        return Some(ActiveTurnSteerRace::Missing);
    }

    let actual_turn_id = message
        .strip_prefix("expected active turn id `")?
        .split_once("` but found `")?
        .1
        .strip_suffix('`')?
        .to_string();
    Some(ActiveTurnSteerRace::ExpectedTurnMismatch { actual_turn_id })
}

#[allow(clippy::too_many_arguments)]
async fn finalize_submit_prompt_response(
    response: app_server::PromptSubmitResponse,
    submitted_prompt: String,
    submitted_attachments: Vec<UserInput>,
    seed_snapshot: SubmitSnapshotSeed,
    submitting_new_thread: bool,
    mut selected_thread_id: Signal<Option<String>>,
    mut live_thread_snapshot: Signal<Option<LiveThreadSnapshot>>,
    mut new_chat_active: Signal<bool>,
    mut protected_thread_id: Signal<Option<String>>,
    mut cached_threads: Signal<Vec<ConversationSummary>>,
    mut composer_status: Signal<Option<String>>,
    mut composer_error: Signal<Option<String>>,
    mut restart_threads: impl FnMut(),
) {
    let active_thread_id = response.thread_id.clone();
    if let Some(thread_id) = &active_thread_id {
        if submitting_new_thread {
            protected_thread_id.set(Some(thread_id.clone()));
            restart_threads();
        }
        selected_thread_id.set(Some(thread_id.clone()));
        new_chat_active.set(false);
    }
    if let Some(thread_id) = active_thread_id.as_deref() {
        let (title, turns, status, cwd) = seed_snapshot;
        seed_live_thread_snapshot(
            thread_id,
            &mut live_thread_snapshot,
            title,
            turns,
            None,
            status,
            cwd,
        );
        apply_optimistic_user_turn_to_signal(
            thread_id,
            &mut live_thread_snapshot,
            response.turn_id.as_deref(),
            &submitted_prompt,
            &submitted_attachments,
        );
    }
    let auto_actions = app_server::auto_response_actions_from_frames(&response.pushed_frames);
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
                    composer_error.set(Some(app_server::user_facing_error_message(err)));
                    composer_status.set(None);
                    return;
                }
            }
        }
    }
    if let Some(thread_id) = active_thread_id.as_deref() {
        apply_live_thread_list_frames_to_signal(&mut cached_threads, &response.pushed_frames);
        apply_live_stream_frames_to_signal(
            thread_id,
            &mut live_thread_snapshot,
            &response.pushed_frames,
        );
    }
    if let Some(error) = app_server::error_message_from_frames(&response.pushed_frames) {
        if let Some(thread_id) = active_thread_id.as_deref() {
            refresh_live_thread_snapshot(thread_id, &mut live_thread_snapshot).await;
        }
        restart_threads();
        composer_error.set(Some(error));
        composer_status.set(None);
        return;
    }
    if stream_frames_end_turn(&response.pushed_frames) {
        if let Some(thread_id) = active_thread_id.as_deref() {
            refresh_live_thread_snapshot(thread_id, &mut live_thread_snapshot).await;
        }
        restart_threads();
        composer_status.set(None);
        return;
    }
    composer_status.set(Some("Streaming response...".to_string()));
    if let Some(error) = refresh_for_live_turn(
        active_thread_id.as_deref(),
        &mut live_thread_snapshot,
        &mut cached_threads,
    )
    .await
    {
        composer_error.set(Some(error));
    }
    restart_threads();
    composer_status.set(None);
}

#[cfg(target_arch = "wasm32")]
fn next_client_request_id() -> String {
    format!("ui-{:.0}", js_sys::Date::now())
}

#[cfg(not(target_arch = "wasm32"))]
fn next_client_request_id() -> String {
    "ui-test".to_string()
}

#[cfg(target_arch = "wasm32")]
fn now_millis() -> i64 {
    js_sys::Date::now() as i64
}

#[cfg(not(target_arch = "wasm32"))]
fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
fn current_browser_url() -> Option<String> {
    web_sys::window().and_then(|window| window.location().href().ok())
}

#[cfg(not(target_arch = "wasm32"))]
fn current_browser_url() -> Option<String> {
    None
}

fn top_app_notice() -> Option<AppNotice> {
    None
}

fn live_snapshot_for_selected(
    snapshot: Option<&LiveThreadSnapshot>,
    selected_thread_id: Option<&str>,
) -> Option<LoadedThreadPayload> {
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

fn seed_live_thread_snapshot(
    thread_id: &str,
    snapshot: &mut Signal<Option<LiveThreadSnapshot>>,
    title: Option<String>,
    turns: Vec<Turn>,
    error: Option<String>,
    status: Option<String>,
    cwd: Option<String>,
) {
    if snapshot
        .peek()
        .as_ref()
        .is_some_and(|existing| existing.thread_id == thread_id)
    {
        return;
    }
    snapshot.set(Some(LiveThreadSnapshot {
        thread_id: thread_id.to_string(),
        title,
        turns,
        error,
        status,
        cwd,
    }));
}

fn set_live_thread_snapshot_error(
    thread_id: &str,
    snapshot: &mut Signal<Option<LiveThreadSnapshot>>,
    error: String,
) {
    let existing = {
        snapshot
            .peek()
            .as_ref()
            .filter(|existing| existing.thread_id == thread_id)
            .cloned()
    };
    if let Some(existing) = existing {
        snapshot.set(Some(LiveThreadSnapshot {
            error: Some(error),
            status: Some("idle".to_string()),
            ..existing
        }));
    }
}

fn apply_optimistic_user_turn_to_signal(
    thread_id: &str,
    snapshot: &mut Signal<Option<LiveThreadSnapshot>>,
    turn_id: Option<&str>,
    prompt: &str,
    attachments: &[UserInput],
) -> bool {
    let Some(mut live_snapshot) = snapshot.peek().clone() else {
        return false;
    };
    if live_snapshot.thread_id != thread_id {
        return false;
    }
    let changed = apply_optimistic_user_turn(&mut live_snapshot, turn_id, prompt, attachments);
    if changed {
        snapshot.set(Some(live_snapshot));
    }
    changed
}

fn apply_optimistic_user_turn(
    snapshot: &mut LiveThreadSnapshot,
    turn_id: Option<&str>,
    prompt: &str,
    attachments: &[UserInput],
) -> bool {
    let content = prompt_submission_user_inputs(prompt, attachments);
    if content.is_empty() {
        return false;
    }
    let user_message = types::user_input_text(&content);
    if let Some(turn_id) = turn_id {
        if let Some(turn) = snapshot
            .turns
            .iter_mut()
            .find(|turn| turn.turn_id.as_deref() == Some(turn_id))
        {
            if turn.user_inputs == content
                && turn.user_message.as_deref() == Some(user_message.as_str())
            {
                return false;
            }
            turn.user_message = Some(user_message);
            turn.user_inputs = content;
            return true;
        }
    }
    if snapshot.turns.last().is_some_and(|turn| {
        turn.turn_id.as_deref() == turn_id
            && turn.user_inputs == content
            && turn.user_message.as_deref() == Some(user_message.as_str())
            && turn.items.is_empty()
    }) {
        return false;
    }
    snapshot.turns.push(Turn {
        user_message: Some(user_message),
        user_inputs: content,
        items: Vec::new(),
        turn_id: turn_id.map(str::to_string),
        status: None,
        work_duration_ms: None,
        active_started_at_ms: None,
    });
    true
}

fn prompt_submission_user_inputs(prompt: &str, attachments: &[UserInput]) -> Vec<UserInput> {
    let mut content = Vec::new();
    if !prompt.is_empty() {
        content.push(UserInput::Text {
            text: prompt.to_string(),
            text_elements: Vec::new(),
        });
    }
    content.extend(attachments.iter().cloned());
    content
}

async fn refresh_live_thread_snapshot(
    thread_id: &str,
    snapshot: &mut Signal<Option<LiveThreadSnapshot>>,
) {
    let previous_snapshot = snapshot.peek().as_ref().cloned();
    match app_server::read_thread(thread_id.to_string()).await {
        Ok(thread) => snapshot.set(Some(live_thread_snapshot_from_response(
            thread_id,
            thread,
            previous_snapshot.as_ref(),
        ))),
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

fn live_thread_snapshot_from_response(
    thread_id: &str,
    thread: app_server::AppServerThreadResponse,
    previous_snapshot: Option<&LiveThreadSnapshot>,
) -> LiveThreadSnapshot {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: thread_id.to_string(),
        title: thread.title,
        turns: thread.turns,
        error: thread.error,
        status: thread.status,
        cwd: thread.cwd,
    };
    if let Some(previous_snapshot) = previous_snapshot {
        preserve_steering_items_from_previous_snapshot(&mut snapshot, previous_snapshot);
    }
    snapshot
}

pub(crate) fn preserve_steering_items_from_previous_snapshot(
    fresh_snapshot: &mut LiveThreadSnapshot,
    previous_snapshot: &LiveThreadSnapshot,
) {
    for previous_turn in previous_snapshot.turns.iter() {
        let steering_items = previous_turn
            .items
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    ThreadItem::SteeringUserMessage { .. } | ThreadItem::Steered { .. }
                )
            })
            .cloned()
            .collect::<Vec<_>>();
        if steering_items.is_empty() {
            continue;
        }
        let restore_message_id = steering_items.iter().find_map(|item| match item {
            ThreadItem::SteeringUserMessage {
                restore_message_id, ..
            } => Some(restore_message_id.as_str()),
            _ => None,
        });
        let target_turn_index = fresh_snapshot
            .turns
            .iter()
            .position(|turn| {
                turn.turn_id == previous_turn.turn_id
                    || restore_message_id.is_some_and(|restore_message_id| {
                        turn.turn_id.as_deref() == Some(restore_message_id)
                    })
                    || (turn.user_message == previous_turn.user_message
                        && turn.user_inputs == previous_turn.user_inputs)
            })
            .or_else(|| fresh_snapshot.turns.len().checked_sub(1));
        let Some(target_turn_index) = target_turn_index else {
            continue;
        };
        let snapshot_status = fresh_snapshot.status.as_deref();
        let previous_turn_was_active = previous_turn.active_started_at_ms.is_some()
            || live_thread_status_is_active(previous_snapshot.status.as_deref());
        if let Some(target_turn) = fresh_snapshot.turns.get_mut(target_turn_index) {
            if turn_refresh_is_still_active(snapshot_status, target_turn)
                || previous_turn_was_active
            {
                preserve_live_agent_messages(target_turn, previous_turn);
            }
            for steering_item in steering_items {
                if !target_turn
                    .items
                    .iter()
                    .any(|item| steering_item_matches(item, &steering_item))
                {
                    target_turn.items.push(steering_item);
                }
            }
        }
    }
}

fn turn_refresh_is_still_active(snapshot_status: Option<&str>, turn: &Turn) -> bool {
    turn.active_started_at_ms.is_some()
        || turn
            .status
            .as_deref()
            .is_some_and(|status| normalized_turn_status_key(status) != "completed")
        || live_thread_status_is_active(snapshot_status)
}

fn preserve_live_agent_messages(target_turn: &mut Turn, previous_turn: &Turn) {
    for previous_item in previous_turn.items.iter() {
        let ThreadItem::AgentMessage {
            id: previous_id,
            text: previous_text,
            ..
        } = previous_item
        else {
            continue;
        };
        let existing_index = target_turn.items.iter().position(|item| {
            matches!(
                item,
                ThreadItem::AgentMessage { id, .. } if id == previous_id
            )
        });
        if let Some(existing_index) = existing_index {
            if let ThreadItem::AgentMessage { text, .. } = &mut target_turn.items[existing_index] {
                if previous_text.len() > text.len() && previous_text.starts_with(text.as_str()) {
                    *text = previous_text.clone();
                }
            }
        } else {
            target_turn.items.push(previous_item.clone());
        }
    }
}

fn steering_item_matches(existing: &ThreadItem, incoming: &ThreadItem) -> bool {
    match (existing, incoming) {
        (
            ThreadItem::SteeringUserMessage {
                id: existing_id,
                restore_message_id: existing_restore_id,
                content: existing_content,
                ..
            },
            ThreadItem::SteeringUserMessage {
                id: incoming_id,
                restore_message_id: incoming_restore_id,
                content: incoming_content,
                ..
            },
        ) => {
            existing_restore_id == incoming_restore_id
                || existing_id == incoming_id
                || existing_content == incoming_content
        }
        (
            ThreadItem::Steered { id: existing_id },
            ThreadItem::SteeringUserMessage {
                restore_message_id, ..
            },
        )
        | (
            ThreadItem::SteeringUserMessage {
                restore_message_id, ..
            },
            ThreadItem::Steered { id: existing_id },
        ) => steering_marker_id_matches_restore_id(existing_id, restore_message_id),
        (ThreadItem::Steered { id: existing_id }, ThreadItem::Steered { id: incoming_id }) => {
            existing_id == incoming_id
        }
        (
            ThreadItem::UserMessage {
                content: existing_content,
                ..
            },
            ThreadItem::SteeringUserMessage {
                content: incoming_content,
                ..
            },
        ) => existing_content == incoming_content,
        _ => false,
    }
}

fn steering_marker_id_matches_restore_id(marker_id: &str, restore_message_id: &str) -> bool {
    marker_id == restore_message_id || marker_id.strip_prefix("steer:") == Some(restore_message_id)
}

fn apply_steer_response_to_snapshot(
    snapshot: &mut Signal<Option<LiveThreadSnapshot>>,
    request: &app_server::TurnSteerRequest,
    response: &app_server::TurnSteerResponse,
) {
    let Some(mut live_snapshot) = snapshot.peek().clone() else {
        return;
    };
    if apply_steer_response_to_live_snapshot(&mut live_snapshot, request, response) {
        snapshot.set(Some(live_snapshot));
    }
}

fn apply_steer_response_to_live_snapshot(
    live_snapshot: &mut LiveThreadSnapshot,
    request: &app_server::TurnSteerRequest,
    response: &app_server::TurnSteerResponse,
) -> bool {
    if live_snapshot.thread_id != request.thread_id {
        return false;
    }
    let steering_turn_index = response
        .turn_id
        .as_deref()
        .and_then(|turn_id| {
            live_snapshot
                .turns
                .iter()
                .position(|turn| turn.turn_id.as_deref() == Some(turn_id))
        })
        .or_else(|| live_snapshot.turns.len().checked_sub(1));
    let Some(steering_turn_index) = steering_turn_index else {
        return false;
    };
    if let Some(turn) = live_snapshot.turns.get_mut(steering_turn_index) {
        if turn.items.iter().any(|item| {
            matches!(
                item,
                ThreadItem::SteeringUserMessage {
                    restore_message_id,
                    ..
                } if restore_message_id == &request.expected_turn_id
            )
        }) {
            return false;
        }
        let mut content = request.attachments.clone();
        let prompt = request.prompt.trim();
        if !prompt.is_empty() {
            content.insert(
                0,
                UserInput::Text {
                    text: prompt.to_string(),
                    text_elements: Vec::new(),
                },
            );
        }
        let steering_id = response
            .turn_id
            .clone()
            .unwrap_or_else(|| format!("steer:{}", request.expected_turn_id));
        turn.items.push(ThreadItem::SteeringUserMessage {
            id: steering_id,
            restore_message_id: request.expected_turn_id.clone(),
            content,
        });
        return true;
    }
    false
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

#[allow(dead_code)]
trait ThreadResourceRefresh {
    fn refresh_thread(&mut self);
}

impl<T: 'static> ThreadResourceRefresh for Resource<T> {
    fn refresh_thread(&mut self) {
        self.restart();
    }
}

#[allow(dead_code)]
fn restart_thread_resource(thread_resource: &mut impl ThreadResourceRefresh) {
    thread_resource.refresh_thread();
}

async fn refresh_for_live_turn(
    thread_id: Option<&str>,
    live_thread_snapshot: &mut Signal<Option<LiveThreadSnapshot>>,
    cached_threads: &mut Signal<Vec<ConversationSummary>>,
) -> Option<String> {
    let thread_id = thread_id.map(str::to_string)?;
    if !live_refresh_should_continue(&thread_id, None) {
        return None;
    }
    let Ok(mut events) = app_server::stream_turn_events(thread_id.clone()).await else {
        refresh_live_thread_snapshot(&thread_id, live_thread_snapshot).await;
        return Some("Failed to open app-server stream.".to_string());
    };
    while let Some(event) = events.recv().await {
        let stream_response = match event {
            Ok(stream_response) => stream_response,
            Err(err) => {
                refresh_live_thread_snapshot(&thread_id, live_thread_snapshot).await;
                return Some(app_server::user_facing_error_message(err));
            }
        };
        let refresh_plan = live_stream_refresh_plan(&stream_response);
        let frame_methods = stream_response
            .frames
            .iter()
            .map(|frame| frame.method.as_str())
            .collect::<Vec<_>>();
        tracing::debug!(
            thread_id = %thread_id,
            closed = stream_response.closed,
            frame_count = stream_response.frames.len(),
            frame_methods = ?frame_methods,
            refresh_snapshot = refresh_plan.refresh_snapshot,
            stop_stream = refresh_plan.stop_stream,
            "ui live stream event received"
        );
        let frame_error = if stream_response
            .frames
            .iter()
            .any(|frame| frame.method == "error" && !live_stream_frame_applies_locally(frame))
        {
            app_server::error_message_from_frames(&stream_response.frames)
        } else {
            None
        };
        if !stream_response.frames.is_empty() {
            respond_to_stream_requests(&stream_response.frames).await;
            apply_live_thread_list_frames_to_signal(cached_threads, &stream_response.frames);
            let snapshot_changed = apply_live_stream_frames_to_signal(
                &thread_id,
                live_thread_snapshot,
                &stream_response.frames,
            );
            tracing::debug!(
            thread_id = %thread_id,
            snapshot_changed,
            needs_render_yield = live_stream_response_needs_render_yield(&stream_response),
                "ui live stream frames applied"
            );
            // Upstream TUI explicitly redraws after every streaming delta:
            // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/streaming.rs#L388-L422
            if snapshot_changed && live_stream_response_needs_render_yield(&stream_response) {
                platform::yield_to_browser_render().await;
            }
        }
        if refresh_plan.refresh_snapshot {
            refresh_live_thread_snapshot(&thread_id, live_thread_snapshot).await;
        }
        if let Some(error) = stream_response.error.clone() {
            return Some(error);
        }
        if let Some(error) = frame_error {
            return Some(error);
        }
        if refresh_plan.stop_stream {
            break;
        }
    }
    None
}

async fn play_replay_route(
    replay: &ReplayRoute,
    thread_id: &str,
    live_thread_snapshot: &mut Signal<Option<LiveThreadSnapshot>>,
) -> Result<(), String> {
    let mut events = app_server::stream_replay_events(replay.name.clone(), replay.speed)
        .await
        .map_err(app_server::user_facing_error_message)?;
    while let Some(event) = events.recv().await {
        let stream_response = event.map_err(app_server::user_facing_error_message)?;
        if !stream_response.frames.is_empty() {
            let snapshot_changed = apply_live_stream_frames_to_signal(
                thread_id,
                live_thread_snapshot,
                &stream_response.frames,
            );
            if snapshot_changed && live_stream_response_needs_render_yield(&stream_response) {
                platform::yield_to_browser_render().await;
            }
        }
        if let Some(error) = stream_response.error {
            return Err(error);
        }
        if stream_response.closed {
            break;
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LiveStreamRefreshPlan {
    refresh_snapshot: bool,
    stop_stream: bool,
}

fn live_stream_refresh_plan(
    response: &app_server::AppServerStreamResponse,
) -> LiveStreamRefreshPlan {
    let terminal_thread_status = response
        .frames
        .iter()
        .any(live_thread_status_frame_is_terminal);
    let idle_thread_status = response.frames.iter().any(live_thread_status_frame_is_idle);
    LiveStreamRefreshPlan {
        refresh_snapshot: response.error.is_some()
            || response.closed
            || terminal_thread_status
            || idle_thread_status,
        stop_stream: response.error.is_some() || response.closed || terminal_thread_status,
    }
}

fn live_thread_status_frame_status(frame: &app_server::AppServerPushedFrame) -> Option<String> {
    if frame.method != "thread/status/changed" {
        return None;
    }
    Some(app_server::thread_status_label(&frame.params["status"]))
}

fn live_thread_status_frame_is_terminal(frame: &app_server::AppServerPushedFrame) -> bool {
    live_thread_status_frame_status(frame)
        .is_some_and(|status| matches!(status.trim().to_ascii_lowercase().as_str(), "system error"))
}

fn live_thread_status_frame_is_idle(frame: &app_server::AppServerPushedFrame) -> bool {
    live_thread_status_frame_status(frame)
        .is_some_and(|status| status.trim().eq_ignore_ascii_case("idle"))
}

fn live_stream_response_needs_render_yield(response: &app_server::AppServerStreamResponse) -> bool {
    response
        .frames
        .iter()
        .any(live_stream_frame_needs_render_yield)
}

fn live_stream_frame_needs_render_yield(frame: &app_server::AppServerPushedFrame) -> bool {
    matches!(
        frame.method.as_str(),
        "item/agentMessage/delta"
            | "item/plan/delta"
            | "item/reasoning/textDelta"
            | "item/reasoning/summaryTextDelta"
            | "item/commandExecution/outputDelta"
            | "command/exec/outputDelta"
            | "process/outputDelta"
            | "item/fileChange/outputDelta"
    )
}

fn live_stream_frame_applies_locally(frame: &app_server::AppServerPushedFrame) -> bool {
    match frame.method.as_str() {
        "thread/started"
        | "thread/status/changed"
        | "thread/name/updated"
        | "thread/archived"
        | "thread/unarchived"
        | "thread/deleted"
        | "thread/closed" => live_thread_list_frame_applies_locally(frame),
        "thread/goal/updated" => thread_goal_updated_frame_applies_locally(&frame.params),
        "thread/goal/cleared" => thread_goal_cleared_frame_applies_locally(&frame.params),
        "thread/settings/updated" => thread_settings_updated_frame_applies_locally(&frame.params),
        "thread/tokenUsage/updated" => {
            thread_token_usage_updated_frame_applies_locally(&frame.params)
        }
        "hook/started" | "hook/completed" => hook_frame_applies_locally(&frame.params),
        "item/autoApprovalReview/started" | "item/autoApprovalReview/completed" => {
            auto_approval_review_frame_applies_locally(&frame.params)
        }
        "rawResponseItem/completed" => {
            raw_response_item_completed_frame_applies_locally(&frame.params)
        }
        "fuzzyFileSearch/sessionUpdated" => {
            fuzzy_file_search_session_updated_frame_applies_locally(&frame.params)
        }
        "fuzzyFileSearch/sessionCompleted" => {
            fuzzy_file_search_session_completed_frame_applies_locally(&frame.params)
        }
        "turn/plan/updated" => turn_plan_updated_frame_applies_locally(&frame.params),
        "turn/diff/updated" => turn_diff_updated_frame_applies_locally(&frame.params),
        "turn/moderationMetadata" => turn_moderation_metadata_frame_applies_locally(&frame.params),
        "serverRequest/resolved" => server_request_resolved_frame_applies_locally(&frame.params),
        "turn/started" | "turn/completed" | "turn/aborted" | "item/agentMessage/delta" => true,
        "error" => live_stream_error_message(&frame.params).is_some(),
        "warning" | "guardianWarning" | "configWarning" | "model/verification" => {
            live_stream_warning_message(frame.method.as_str(), &frame.params).is_some()
        }
        "item/plan/delta" | "item/reasoning/textDelta" | "item/reasoning/summaryTextDelta" => frame
            .params
            .get("delta")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|delta| !delta.is_empty()),
        "item/reasoning/summaryPartAdded" => frame
            .params
            .get("itemId")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|item_id| !item_id.is_empty()),
        "item/commandExecution/outputDelta" => frame
            .params
            .get("delta")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|delta| !delta.is_empty()),
        "command/exec/outputDelta" => {
            live_base64_output_delta(&frame.params).is_some()
                || live_output_cap_reached(&frame.params)
        }
        "process/outputDelta" => {
            live_base64_output_delta(&frame.params).is_some()
                || live_output_cap_reached(&frame.params)
        }
        "process/exited" => process_exited_frame_applies_locally(&frame.params),
        "item/commandExecution/terminalInteraction" => frame.params.get("stdin").is_some(),
        "item/fileChange/outputDelta" => frame
            .params
            .get("delta")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|delta| !delta.is_empty()),
        "item/fileChange/patchUpdated" => frame.params.get("changes").is_some(),
        "item/mcpToolCall/progress" => mcp_tool_call_progress_frame_applies_locally(&frame.params),
        "thread/compacted" => context_compacted_frame_applies_locally(&frame.params),
        "model/rerouted" => model_rerouted_frame_applies_locally(&frame.params),
        "model/safetyBuffering/updated" => {
            model_safety_buffering_frame_applies_locally(&frame.params)
        }
        "deprecationNotice" => deprecation_notice_frame_applies_locally(&frame.params),
        "item/started" | "item/updated" | "item/completed" => frame
            .params
            .get("item")
            .and_then(app_server::item_from_value)
            .is_some(),
        _ => false,
    }
}

fn apply_live_thread_list_frames_to_signal(
    cached_threads: &mut Signal<Vec<ConversationSummary>>,
    frames: &[app_server::AppServerPushedFrame],
) -> bool {
    let mut conversations = cached_threads.peek().clone();
    let changed = apply_live_thread_list_frames(&mut conversations, frames);
    if changed {
        cached_threads.set(conversations);
    }
    changed
}

fn apply_live_thread_metadata_frame_to_snapshot(
    snapshot: &mut LiveThreadSnapshot,
    frame: &app_server::AppServerPushedFrame,
) -> bool {
    if !live_frame_matches_snapshot(snapshot, frame) {
        return false;
    }
    match frame.method.as_str() {
        "thread/status/changed" => {
            let status = app_server::thread_status_label(&frame.params["status"]);
            if snapshot.status.as_deref() == Some(status.as_str()) {
                return false;
            }
            snapshot.status = Some(status);
            true
        }
        "thread/name/updated" => {
            let title = conversation_title_from_name_or_preview(
                frame
                    .params
                    .get("threadName")
                    .and_then(serde_json::Value::as_str),
                snapshot.title.as_deref().unwrap_or_default(),
            );
            if snapshot.title.as_deref() == Some(title.as_str()) {
                return false;
            }
            snapshot.title = Some(title);
            true
        }
        _ => false,
    }
}

fn apply_live_thread_removed_frame_to_snapshot(
    snapshot: &mut LiveThreadSnapshot,
    frame: &app_server::AppServerPushedFrame,
) -> bool {
    if !live_frame_matches_snapshot(snapshot, frame) {
        return false;
    }
    let status = match frame.method.as_str() {
        "thread/archived" => "archived",
        "thread/unarchived" => "idle",
        "thread/deleted" => "deleted",
        "thread/closed" => "closed",
        _ => return false,
    };
    if snapshot.status.as_deref() == Some(status) {
        return false;
    }
    snapshot.status = Some(status.to_string());
    true
}

fn apply_live_stream_frames_to_signal(
    thread_id: &str,
    snapshot: &mut Signal<Option<LiveThreadSnapshot>>,
    frames: &[app_server::AppServerPushedFrame],
) -> bool {
    let Some(mut live_snapshot) = snapshot.peek().clone() else {
        return false;
    };
    if live_snapshot.thread_id != thread_id {
        return false;
    }
    let changed = apply_live_stream_frames_to_snapshot(&mut live_snapshot, frames);
    if changed {
        snapshot.set(Some(live_snapshot));
    }
    changed
}

fn apply_live_stream_frames_to_snapshot(
    snapshot: &mut LiveThreadSnapshot,
    frames: &[app_server::AppServerPushedFrame],
) -> bool {
    let mut changed = false;
    for frame in frames {
        if live_frame_matches_snapshot(snapshot, frame) {
            changed = apply_live_stream_frame_to_snapshot(snapshot, frame) || changed;
        }
    }
    changed
}

fn live_frame_matches_snapshot(
    snapshot: &LiveThreadSnapshot,
    frame: &app_server::AppServerPushedFrame,
) -> bool {
    frame
        .params
        .get("threadId")
        .and_then(serde_json::Value::as_str)
        .or_else(|| {
            frame
                .params
                .get("thread")
                .and_then(|thread| thread.get("id"))
                .and_then(serde_json::Value::as_str)
        })
        .is_none_or(|thread_id| thread_id == snapshot.thread_id)
}

fn apply_live_stream_frame_to_snapshot(
    snapshot: &mut LiveThreadSnapshot,
    frame: &app_server::AppServerPushedFrame,
) -> bool {
    match frame.method.as_str() {
        "thread/status/changed" | "thread/name/updated" => {
            apply_live_thread_metadata_frame_to_snapshot(snapshot, frame)
        }
        "thread/archived" | "thread/unarchived" | "thread/deleted" | "thread/closed" => {
            apply_live_thread_removed_frame_to_snapshot(snapshot, frame)
        }
        "thread/started" => apply_live_thread_started_to_snapshot(snapshot, frame),
        "thread/goal/updated" => apply_live_thread_goal_updated(snapshot, &frame.params),
        "thread/goal/cleared" => apply_live_thread_goal_cleared(snapshot, &frame.params),
        "thread/settings/updated" => apply_live_thread_settings_updated(snapshot, &frame.params),
        "thread/tokenUsage/updated" => {
            apply_live_thread_token_usage_updated(snapshot, &frame.params)
        }
        "hook/started" | "hook/completed" => {
            apply_live_hook_notification(snapshot, frame.method.as_str(), &frame.params)
        }
        "item/autoApprovalReview/started" | "item/autoApprovalReview/completed" => {
            apply_live_auto_approval_review(snapshot, frame.method.as_str(), &frame.params)
        }
        "rawResponseItem/completed" => {
            apply_live_raw_response_item_completed(snapshot, &frame.params)
        }
        "fuzzyFileSearch/sessionUpdated" => {
            apply_live_fuzzy_file_search_session_updated(snapshot, &frame.params)
        }
        "fuzzyFileSearch/sessionCompleted" => {
            apply_live_fuzzy_file_search_session_completed(snapshot, &frame.params)
        }
        "turn/plan/updated" => apply_live_turn_plan_updated(snapshot, &frame.params),
        "turn/diff/updated" => apply_live_turn_diff_updated(snapshot, &frame.params),
        "turn/moderationMetadata" => apply_live_turn_moderation_metadata(snapshot, &frame.params),
        "serverRequest/resolved" => apply_live_server_request_resolved(&frame.params),
        "turn/started" => {
            let turn_id = frame
                .params
                .get("turn")
                .and_then(|turn| turn.get("id"))
                .and_then(serde_json::Value::as_str)
                .or_else(|| {
                    frame
                        .params
                        .get("turnId")
                        .and_then(serde_json::Value::as_str)
                });
            let Some(turn) = ensure_live_turn(snapshot, turn_id) else {
                return false;
            };
            mark_turn_active(turn);
            snapshot.status = Some("active".to_string());
            true
        }
        "turn/completed" => apply_live_turn_completed(snapshot, &frame.params),
        "turn/aborted" => apply_live_turn_aborted(snapshot, &frame.params),
        "error" => apply_live_error(snapshot, &frame.params),
        "warning" | "guardianWarning" | "configWarning" | "model/verification" => {
            apply_live_warning(snapshot, frame.method.as_str(), &frame.params)
        }
        "item/agentMessage/delta" => append_live_agent_delta(snapshot, &frame.params),
        "item/plan/delta" => append_live_plan_delta(snapshot, &frame.params),
        "item/reasoning/textDelta" => {
            append_live_reasoning_delta(snapshot, &frame.params, ReasoningDeltaKind::Content)
        }
        "item/reasoning/summaryTextDelta" => {
            append_live_reasoning_delta(snapshot, &frame.params, ReasoningDeltaKind::Summary)
        }
        "item/reasoning/summaryPartAdded" => {
            append_live_reasoning_section_break(snapshot, &frame.params)
        }
        "item/commandExecution/outputDelta" => {
            append_live_command_output_delta(snapshot, &frame.params)
        }
        "command/exec/outputDelta" => {
            append_live_command_exec_output_delta(snapshot, &frame.params)
        }
        "process/outputDelta" => append_live_process_output_delta(snapshot, &frame.params),
        "process/exited" => apply_live_process_exited(snapshot, &frame.params),
        "item/commandExecution/terminalInteraction" => {
            append_live_terminal_interaction(snapshot, &frame.params)
        }
        "item/fileChange/outputDelta" => {
            append_live_file_change_output_delta(snapshot, &frame.params)
        }
        "item/fileChange/patchUpdated" => {
            apply_live_file_change_patch_updated(snapshot, &frame.params)
        }
        "item/mcpToolCall/progress" => apply_live_mcp_tool_call_progress(snapshot, &frame.params),
        "thread/compacted" => apply_live_context_compacted(snapshot, &frame.params),
        "model/rerouted" => apply_live_model_rerouted(snapshot, &frame.params),
        "model/safetyBuffering/updated" => {
            apply_live_model_safety_buffering(snapshot, &frame.params)
        }
        "deprecationNotice" => apply_live_deprecation_notice(snapshot, &frame.params),
        "item/started" | "item/updated" | "item/completed" => {
            apply_live_item_snapshot(snapshot, &frame.params, frame.method.as_str())
        }
        _ => false,
    }
}

fn turn_plan_updated_frame_applies_locally(params: &serde_json::Value) -> bool {
    params
        .get("plan")
        .and_then(serde_json::Value::as_array)
        .is_some()
}

fn turn_diff_updated_frame_applies_locally(params: &serde_json::Value) -> bool {
    params
        .get("diff")
        .and_then(serde_json::Value::as_str)
        .is_some()
}

fn turn_moderation_metadata_frame_applies_locally(params: &serde_json::Value) -> bool {
    params.get("metadata").is_some()
}

fn server_request_resolved_frame_applies_locally(params: &serde_json::Value) -> bool {
    params.get("requestId").is_some()
}

fn process_exited_frame_applies_locally(params: &serde_json::Value) -> bool {
    params
        .get("processHandle")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|handle| !handle.trim().is_empty())
        && params
            .get("exitCode")
            .and_then(serde_json::Value::as_i64)
            .is_some()
}

fn mcp_tool_call_progress_frame_applies_locally(params: &serde_json::Value) -> bool {
    params
        .get("itemId")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|item_id| !item_id.trim().is_empty())
        && params
            .get("message")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|message| !message.trim().is_empty())
}

fn context_compacted_frame_applies_locally(params: &serde_json::Value) -> bool {
    params
        .get("turnId")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|turn_id| !turn_id.trim().is_empty())
}

fn model_rerouted_frame_applies_locally(params: &serde_json::Value) -> bool {
    params
        .get("fromModel")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|model| !model.trim().is_empty())
        && params
            .get("toModel")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|model| !model.trim().is_empty())
}

fn model_safety_buffering_frame_applies_locally(params: &serde_json::Value) -> bool {
    params
        .get("model")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|model| !model.trim().is_empty())
}

fn deprecation_notice_frame_applies_locally(params: &serde_json::Value) -> bool {
    params
        .get("summary")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|summary| !summary.trim().is_empty())
}

fn thread_goal_updated_frame_applies_locally(params: &serde_json::Value) -> bool {
    non_empty_param(params, "threadId").is_some() && params.get("goal").is_some()
}

fn thread_goal_cleared_frame_applies_locally(params: &serde_json::Value) -> bool {
    non_empty_param(params, "threadId").is_some()
}

fn thread_settings_updated_frame_applies_locally(params: &serde_json::Value) -> bool {
    non_empty_param(params, "threadId").is_some() && params.get("settings").is_some()
}

fn thread_token_usage_updated_frame_applies_locally(params: &serde_json::Value) -> bool {
    non_empty_param(params, "threadId").is_some()
        && (params.get("tokenUsage").is_some() || params.get("usage").is_some())
}

fn hook_frame_applies_locally(params: &serde_json::Value) -> bool {
    non_empty_param(params, "threadId").is_some() && params.get("run").is_some()
}

fn auto_approval_review_frame_applies_locally(params: &serde_json::Value) -> bool {
    non_empty_param(params, "threadId").is_some() && non_empty_param(params, "reviewId").is_some()
}

fn raw_response_item_completed_frame_applies_locally(params: &serde_json::Value) -> bool {
    non_empty_param(params, "threadId").is_some() && params.get("item").is_some()
}

fn fuzzy_file_search_session_updated_frame_applies_locally(params: &serde_json::Value) -> bool {
    non_empty_param(params, "sessionId").is_some() && params.get("files").is_some()
}

fn fuzzy_file_search_session_completed_frame_applies_locally(params: &serde_json::Value) -> bool {
    non_empty_param(params, "sessionId").is_some()
}

fn non_empty_param<'a>(params: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    params
        .get(key)
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn apply_live_turn_plan_updated(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let text = format_live_plan_update(params);
    if text.is_empty() {
        return false;
    }
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        return false;
    };
    mark_turn_active(turn);
    upsert_turn_item(
        turn,
        ThreadItem::Plan {
            id: turn_id
                .map(|turn_id| format!("turn-plan:{turn_id}"))
                .unwrap_or_else(|| "turn-plan".to_string()),
            text,
        },
    );
    true
}

fn apply_live_turn_diff_updated(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(diff) = params.get("diff").and_then(serde_json::Value::as_str) else {
        return false;
    };
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        return false;
    };
    mark_turn_active(turn);
    upsert_turn_item(
        turn,
        ThreadItem::Raw {
            id: Some(
                turn_id
                    .map(|turn_id| format!("turn-diff:{turn_id}"))
                    .unwrap_or_else(|| "turn-diff".to_string()),
            ),
            label: "turn diff".to_string(),
            data: serde_json::json!({
                "diff": diff,
                "event": params,
            }),
        },
    );
    true
}

fn apply_live_turn_moderation_metadata(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(metadata) = params.get("metadata") else {
        return false;
    };
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        return false;
    };
    upsert_turn_item(
        turn,
        ThreadItem::Raw {
            id: Some(
                turn_id
                    .map(|turn_id| format!("turn-moderation:{turn_id}"))
                    .unwrap_or_else(|| "turn-moderation".to_string()),
            ),
            label: "moderation metadata".to_string(),
            data: metadata.clone(),
        },
    );
    true
}

fn apply_live_server_request_resolved(params: &serde_json::Value) -> bool {
    server_request_resolved_frame_applies_locally(params)
}

fn format_live_plan_update(params: &serde_json::Value) -> String {
    let mut lines = Vec::new();
    if let Some(explanation) = params
        .get("explanation")
        .and_then(serde_json::Value::as_str)
    {
        if !explanation.trim().is_empty() {
            lines.push(explanation.trim().to_string());
        }
    }
    if let Some(plan) = params.get("plan").and_then(serde_json::Value::as_array) {
        for item in plan {
            let step = item
                .get("step")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .trim();
            if step.is_empty() {
                continue;
            }
            let marker = match item
                .get("status")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
            {
                "completed" => "[x]",
                "inProgress" | "in_progress" => "[~]",
                _ => "[ ]",
            };
            lines.push(format!("{marker} {step}"));
        }
    }
    lines.join("\n")
}

fn apply_live_warning(
    snapshot: &mut LiveThreadSnapshot,
    method: &str,
    params: &serde_json::Value,
) -> bool {
    let Some(message) = live_stream_warning_message(method, params) else {
        return false;
    };
    if is_hidden_live_warning(&message) {
        return false;
    }
    let warning_id = format!("live-warning:{method}:{message}");
    let turn = live_diagnostic_turn_mut(snapshot);
    upsert_turn_item(
        turn,
        ThreadItem::Raw {
            id: Some(warning_id),
            label: "warning".to_string(),
            data: serde_json::json!({
                "message": message,
                "event": params,
            }),
        },
    );
    true
}

fn apply_live_error(snapshot: &mut LiveThreadSnapshot, params: &serde_json::Value) -> bool {
    let Some(message) = live_stream_error_message(params) else {
        return false;
    };
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        return false;
    };
    if params
        .get("willRetry")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
    {
        mark_turn_active(turn);
        snapshot.status = Some("active".to_string());
        return true;
    }
    turn.status = Some("failed".to_string());
    turn.active_started_at_ms = None;
    let error_id = turn_id
        .map(|turn_id| format!("live-error:{turn_id}"))
        .unwrap_or_else(|| "live-error".to_string());
    let label = if live_error_renders_as_warning(params) {
        "warning"
    } else {
        "error"
    };
    upsert_turn_item(
        turn,
        ThreadItem::Raw {
            id: Some(error_id),
            label: label.to_string(),
            data: serde_json::json!({
                "message": message,
                "event": params,
            }),
        },
    );
    snapshot.status = Some("idle".to_string());
    true
}

fn live_error_renders_as_warning(params: &serde_json::Value) -> bool {
    let Some(codex_error_info) = params
        .get("error")
        .and_then(|error| error.get("codexErrorInfo"))
    else {
        return false;
    };
    if codex_error_info
        .as_str()
        .is_some_and(|info| info == "serverOverloaded" || info == "ServerOverloaded")
    {
        return true;
    }
    codex_error_info
        .as_object()
        .is_some_and(|info| info.contains_key("serverOverloaded"))
}

fn live_stream_warning_message(method: &str, params: &serde_json::Value) -> Option<String> {
    if method == "model/verification" {
        return live_model_verification_warning_message(params);
    }
    params
        .get("message")
        .or_else(|| params.get("summary"))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|message| !message.is_empty())
        .map(String::from)
}

fn is_hidden_live_warning(message: &str) -> bool {
    message.starts_with("Ignoring malformed agent role definition:")
}

fn live_model_verification_warning_message(params: &serde_json::Value) -> Option<String> {
    let labels = params
        .get("verifications")?
        .as_array()?
        .iter()
        .filter_map(model_verification_label)
        .collect::<Vec<_>>();
    if labels.is_empty() {
        return None;
    }
    Some(format!(
        "Because this model produced multiple flags for possible cybersecurity risk, extra safety checks are on: {}. Learn more at https://chatgpt.com/cyber.",
        labels.join(", ")
    ))
}

fn model_verification_label(value: &serde_json::Value) -> Option<String> {
    let raw = value.as_str().or_else(|| value.get("type")?.as_str())?;
    let label = match raw {
        "trustedAccessForCyber" | "TrustedAccessForCyber" => "Trusted Access for Cyber".to_string(),
        other => humanize_camel_case(other),
    };
    Some(label).filter(|label| !label.trim().is_empty())
}

fn humanize_camel_case(value: &str) -> String {
    let mut result = String::new();
    for (index, ch) in value.chars().enumerate() {
        if index > 0 && ch.is_ascii_uppercase() {
            result.push(' ');
        }
        if index == 0 {
            result.extend(ch.to_uppercase());
        } else {
            result.push(ch);
        }
    }
    result
}

fn live_stream_error_message(params: &serde_json::Value) -> Option<String> {
    params
        .get("error")
        .and_then(|error| error.get("message"))
        .or_else(|| params.get("message"))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|message| !message.is_empty())
        .map(String::from)
}

fn live_diagnostic_turn_mut(snapshot: &mut LiveThreadSnapshot) -> &mut Turn {
    if snapshot.turns.is_empty() {
        snapshot.turns.push(Turn {
            user_message: None,
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: None,
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        });
    }
    snapshot
        .turns
        .last_mut()
        .expect("diagnostic turn exists after push")
}

fn apply_live_turn_aborted(snapshot: &mut LiveThreadSnapshot, params: &serde_json::Value) -> bool {
    let turn_id = params
        .get("turn")
        .and_then(|turn| turn.get("id"))
        .and_then(serde_json::Value::as_str)
        .or_else(|| params.get("turnId").and_then(serde_json::Value::as_str));
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        return false;
    };
    turn.status = Some("interrupted".to_string());
    turn.active_started_at_ms = None;
    interrupt_started_raw_items(turn);
    if let Some(duration_ms) = params
        .get("turn")
        .and_then(|turn| turn.get("durationMs"))
        .and_then(serde_json::Value::as_i64)
        .or_else(|| params.get("durationMs").and_then(serde_json::Value::as_i64))
    {
        turn.work_duration_ms = Some(duration_ms);
    }
    true
}

fn interrupt_started_raw_items(turn: &mut Turn) {
    for item in &mut turn.items {
        let ThreadItem::Raw { data, .. } = item else {
            continue;
        };
        if data.get("status").and_then(serde_json::Value::as_str) == Some("started") {
            data["status"] = serde_json::Value::String("interrupted".to_string());
        }
    }
}

fn apply_live_turn_completed(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let turn = params.get("turn");
    let turn_id = turn
        .and_then(|turn| turn.get("id"))
        .and_then(serde_json::Value::as_str)
        .or_else(|| params.get("turnId").and_then(serde_json::Value::as_str));
    let Some(turn_item) = ensure_live_turn(snapshot, turn_id) else {
        return false;
    };
    turn_item.active_started_at_ms = None;
    if let Some(duration_ms) = turn
        .and_then(|turn| turn.get("durationMs"))
        .and_then(serde_json::Value::as_i64)
        .or_else(|| params.get("durationMs").and_then(serde_json::Value::as_i64))
    {
        turn_item.work_duration_ms = Some(duration_ms);
    }
    let status = turn
        .and_then(|turn| turn.get("status"))
        .and_then(serde_json::Value::as_str)
        .or_else(|| params.get("status").and_then(serde_json::Value::as_str));
    match status.map(normalized_turn_status_key).as_deref() {
        Some("interrupted") => turn_item.status = Some("interrupted".to_string()),
        Some("failed") => turn_item.status = Some("failed".to_string()),
        _ => {
            if turn_item.status.as_deref() != Some("interrupted") {
                turn_item.status = None;
            }
        }
    }
    if turn_item
        .items
        .iter()
        .any(|item| matches!(item, ThreadItem::SteeringUserMessage { .. }))
        && !turn_item
            .items
            .iter()
            .any(|item| matches!(item, ThreadItem::Steered { .. }))
    {
        let steering_id = turn_item
            .items
            .iter()
            .find_map(|item| match item {
                ThreadItem::SteeringUserMessage { id, .. } => Some(id.clone()),
                _ => None,
            })
            .unwrap_or_else(|| {
                turn_id
                    .map(|turn_id| format!("steered:{turn_id}"))
                    .unwrap_or_else(|| "steered".to_string())
            });
        let steered_id = if steering_id.starts_with("steered:") {
            steering_id
        } else {
            format!("steered:{steering_id}")
        };
        turn_item.items.push(ThreadItem::Steered { id: steered_id });
    }
    snapshot.status = Some("idle".to_string());
    true
}

fn append_live_agent_delta(snapshot: &mut LiveThreadSnapshot, params: &serde_json::Value) -> bool {
    let delta = params
        .get("delta")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if delta.is_empty() {
        return false;
    }
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let item_id = params
        .get("itemId")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or("live-agent-message");
    let matched_turn_index = turn_id.and_then(|turn_id| {
        snapshot
            .turns
            .iter()
            .position(|turn| turn.turn_id.as_deref() == Some(turn_id))
    });
    let matched_turn_item_ids = matched_turn_index.map(|index| {
        snapshot.turns[index]
            .items
            .iter()
            .filter_map(thread_item_id)
            .collect::<Vec<_>>()
    });
    tracing::debug!(
        turn_id = ?turn_id,
        item_id,
        delta_len = delta.len(),
        snapshot_status = ?snapshot.status,
        turns_len = snapshot.turns.len(),
        matched_turn_index,
        latest_turn_id = ?snapshot.turns.last().and_then(|turn| turn.turn_id.as_deref()),
        matched_turn_active = matched_turn_index
            .and_then(|index| snapshot.turns.get(index))
            .is_some_and(|turn| turn.active_started_at_ms.is_some()),
        matched_turn_status = ?matched_turn_index
            .and_then(|index| snapshot.turns.get(index))
            .and_then(|turn| turn.status.as_deref()),
        matched_turn_item_ids = ?matched_turn_item_ids,
        "ui live agent delta received"
    );
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        tracing::debug!(
            turn_id = ?turn_id,
            item_id,
            "ui live agent delta skipped because target turn is closed"
        );
        return false;
    };
    mark_turn_active(turn);
    let item = agent_message_item_mut(turn, item_id);
    if let ThreadItem::AgentMessage { text, .. } = item {
        text.push_str(delta);
        tracing::debug!(
            turn_id = ?turn_id,
            item_id,
            delta_len = delta.len(),
            current_len = text.len(),
            "ui live agent delta appended"
        );
        return true;
    }
    false
}

fn append_live_plan_delta(snapshot: &mut LiveThreadSnapshot, params: &serde_json::Value) -> bool {
    let delta = params
        .get("delta")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if delta.is_empty() {
        return false;
    }
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let item_id = params
        .get("itemId")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or("live-plan");
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        return false;
    };
    mark_turn_active(turn);
    let item = plan_item_mut(turn, item_id);
    if let ThreadItem::Plan { text, .. } = item {
        text.push_str(delta);
        return true;
    }
    false
}

#[derive(Clone, Copy)]
enum ReasoningDeltaKind {
    Summary,
    Content,
}

fn append_live_reasoning_delta(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
    kind: ReasoningDeltaKind,
) -> bool {
    let delta = params
        .get("delta")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if delta.is_empty() {
        return false;
    }
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let item_id = params
        .get("itemId")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or("live-reasoning");
    let index_key = match kind {
        ReasoningDeltaKind::Summary => "summaryIndex",
        ReasoningDeltaKind::Content => "contentIndex",
    };
    let index = params
        .get(index_key)
        .and_then(serde_json::Value::as_i64)
        .unwrap_or_default();
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        return false;
    };
    mark_turn_active(turn);
    let item = reasoning_item_mut(turn, item_id);
    if let ThreadItem::Reasoning {
        summary, content, ..
    } = item
    {
        match kind {
            ReasoningDeltaKind::Summary => append_indexed_text(summary, index, delta),
            ReasoningDeltaKind::Content => append_indexed_text(content, index, delta),
        }
        return true;
    }
    false
}

fn append_live_reasoning_section_break(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let item_id = params
        .get("itemId")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or("live-reasoning");
    let index = params
        .get("summaryIndex")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or_default();
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        return false;
    };
    mark_turn_active(turn);
    let item = reasoning_item_mut(turn, item_id);
    if let ThreadItem::Reasoning { summary, .. } = item {
        ensure_indexed_text(summary, index);
        return true;
    }
    false
}

fn append_indexed_text(target: &mut Vec<String>, index: i64, delta: &str) {
    let index = ensure_indexed_text(target, index);
    target[index].push_str(delta);
}

fn ensure_indexed_text(target: &mut Vec<String>, index: i64) -> usize {
    let index = usize::try_from(index).unwrap_or_default();
    if target.len() <= index {
        target.resize_with(index + 1, String::new);
    }
    index
}

fn append_live_command_output_delta(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let delta = params
        .get("delta")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if delta.is_empty() {
        return false;
    }
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let item_id = params
        .get("itemId")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or("live-command");
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        return false;
    };
    mark_turn_active(turn);
    let item = command_execution_item_mut(turn, item_id);
    if let ThreadItem::CommandExecution { output, .. } = item {
        output.get_or_insert_with(String::new).push_str(delta);
        return true;
    }
    false
}

fn append_live_command_exec_output_delta(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(process_id) = params
        .get("processId")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|process_id| !process_id.is_empty())
    else {
        return false;
    };
    let Some(delta) = live_stream_output_delta(params) else {
        return false;
    };
    let Some(turn) = ensure_live_turn(snapshot, None) else {
        return false;
    };
    mark_turn_active(turn);
    let item_id = format!("command-exec:{process_id}");
    append_command_output(turn, &item_id, &delta)
}

fn append_live_process_output_delta(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(process_handle) = params
        .get("processHandle")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|process_handle| !process_handle.is_empty())
    else {
        return false;
    };
    let Some(delta) = live_stream_output_delta(params) else {
        return false;
    };
    let Some(turn) = ensure_live_turn(snapshot, None) else {
        return false;
    };
    mark_turn_active(turn);
    let item_id = format!("process:{process_handle}");
    append_command_output(turn, &item_id, &delta)
}

fn apply_live_process_exited(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(process_handle) = params
        .get("processHandle")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|process_handle| !process_handle.is_empty())
    else {
        return false;
    };
    let Some(exit_code) = params
        .get("exitCode")
        .and_then(serde_json::Value::as_i64)
        .and_then(|exit_code| i32::try_from(exit_code).ok())
    else {
        return false;
    };
    let Some(turn) = ensure_live_turn(snapshot, None) else {
        return false;
    };
    let item_id = format!("process:{process_handle}");
    let item = command_execution_item_mut(turn, &item_id);
    if let ThreadItem::CommandExecution {
        status,
        output,
        exit_code: item_exit_code,
        ..
    } = item
    {
        *status = if exit_code == 0 {
            "completed".to_string()
        } else {
            "failed".to_string()
        };
        *item_exit_code = Some(exit_code);
        append_buffered_process_output(output, params);
        return true;
    }
    false
}

fn append_command_output(turn: &mut Turn, item_id: &str, delta: &str) -> bool {
    let item = command_execution_item_mut(turn, item_id);
    if let ThreadItem::CommandExecution { output, .. } = item {
        output.get_or_insert_with(String::new).push_str(delta);
        return true;
    }
    false
}

fn append_buffered_process_output(output: &mut Option<String>, params: &serde_json::Value) {
    let output = output.get_or_insert_with(String::new);
    for key in ["stdout", "stderr"] {
        if let Some(text) = params.get(key).and_then(serde_json::Value::as_str) {
            output.push_str(text);
        }
        let cap_key = format!("{key}CapReached");
        if params
            .get(&cap_key)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
        {
            output.push_str(&format!("[{key} output truncated]\n"));
        }
    }
}

fn live_stream_output_delta(params: &serde_json::Value) -> Option<String> {
    let mut output = live_base64_output_delta(params).unwrap_or_default();
    if live_output_cap_reached(params) {
        let stream = params
            .get("stream")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("output");
        output.push_str(&format!("[{stream} output truncated]\n"));
    }
    if output.is_empty() {
        None
    } else {
        Some(output)
    }
}

fn live_base64_output_delta(params: &serde_json::Value) -> Option<String> {
    let encoded = params
        .get("deltaBase64")
        .and_then(serde_json::Value::as_str)?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    if bytes.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(&bytes).to_string())
}

fn live_output_cap_reached(params: &serde_json::Value) -> bool {
    params
        .get("capReached")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

fn append_live_terminal_interaction(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let stdin = params
        .get("stdin")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let item_id = params
        .get("itemId")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or("live-command");
    let Some(turn) = ensure_incremental_live_turn(snapshot, turn_id) else {
        return false;
    };
    mark_turn_active(turn);
    let item = command_execution_item_mut(turn, item_id);
    if let ThreadItem::CommandExecution { output, .. } = item {
        let output = output.get_or_insert_with(String::new);
        if stdin.is_empty() {
            output.push_str("[Waited for background terminal]\n");
        } else {
            output.push_str("[Interacted with background terminal]\n");
            output.push_str(stdin);
            if !stdin.ends_with('\n') {
                output.push('\n');
            }
        }
        return true;
    }
    false
}

fn append_live_file_change_output_delta(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let delta = params
        .get("delta")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if delta.is_empty() {
        return false;
    }
    let item_id = params
        .get("itemId")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or("live-file-change-output");
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let Some(turn) = ensure_live_turn(snapshot, turn_id) else {
        return false;
    };
    mark_turn_active(turn);
    let raw_id = format!("file-change-output:{item_id}");
    let mut output = turn
        .items
        .iter()
        .find_map(|item| match item {
            ThreadItem::Raw { id, data, .. } if id.as_deref() == Some(raw_id.as_str()) => data
                .get("output")
                .and_then(serde_json::Value::as_str)
                .map(String::from),
            _ => None,
        })
        .unwrap_or_default();
    output.push_str(delta);
    upsert_turn_item(
        turn,
        ThreadItem::Raw {
            id: Some(raw_id),
            label: "file change output".to_string(),
            data: serde_json::json!({
                "output": output,
                "event": params,
            }),
        },
    );
    true
}

fn apply_live_file_change_patch_updated(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let item_id = params
        .get("itemId")
        .and_then(serde_json::Value::as_str)
        .filter(|id| !id.is_empty())
        .unwrap_or("live-file-change");
    let Some(changes) = params.get("changes") else {
        return false;
    };
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let Some(turn) = ensure_live_turn(snapshot, turn_id) else {
        return false;
    };
    mark_turn_active(turn);
    upsert_turn_item(
        turn,
        app_server::file_change_item_from_changes(item_id, changes),
    );
    true
}

fn apply_live_mcp_tool_call_progress(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(message) = params
        .get("message")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|message| !message.is_empty())
    else {
        return false;
    };
    let Some(item_id) = params
        .get("itemId")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|item_id| !item_id.is_empty())
    else {
        return false;
    };
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let Some(turn) = ensure_live_turn(snapshot, turn_id) else {
        return false;
    };
    mark_turn_active(turn);
    if let Some(ThreadItem::McpToolCall { status, .. }) = turn
        .items
        .iter_mut()
        .find(|item| item_id_matches(item, item_id))
    {
        *status = "running".to_string();
    }
    upsert_turn_item(
        turn,
        ThreadItem::Raw {
            id: Some(format!("mcp-progress:{item_id}")),
            label: "mcp progress".to_string(),
            data: serde_json::json!({
                "message": message,
                "event": params,
            }),
        },
    );
    true
}

fn apply_live_context_compacted(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let Some(turn) = ensure_live_turn(snapshot, turn_id) else {
        return false;
    };
    upsert_turn_item(
        turn,
        ThreadItem::ContextCompaction {
            id: turn_id
                .map(|turn_id| format!("context-compaction:{turn_id}"))
                .unwrap_or_else(|| "context-compaction".to_string()),
        },
    );
    true
}

fn apply_live_model_rerouted(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(from_model) = params
        .get("fromModel")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|model| !model.is_empty())
    else {
        return false;
    };
    let Some(to_model) = params
        .get("toModel")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|model| !model.is_empty())
    else {
        return false;
    };
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let Some(turn) = ensure_live_turn(snapshot, turn_id) else {
        return false;
    };
    upsert_turn_item(
        turn,
        ThreadItem::LifecycleNotice {
            id: turn_id
                .map(|turn_id| format!("model-rerouted:{turn_id}"))
                .unwrap_or_else(|| "model-rerouted".to_string()),
            text: format!("Model rerouted from {from_model} to {to_model}"),
        },
    );
    true
}

fn apply_live_model_safety_buffering(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(model) = params
        .get("model")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|model| !model.is_empty())
    else {
        return false;
    };
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let Some(turn) = ensure_live_turn(snapshot, turn_id) else {
        return false;
    };
    let faster_model = params
        .get("fasterModel")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|model| !model.is_empty());
    let text = faster_model.map_or_else(
        || format!("Safety buffering active for {model}"),
        |faster_model| {
            format!("Safety buffering active for {model}; faster model available: {faster_model}")
        },
    );
    upsert_turn_item(
        turn,
        ThreadItem::Raw {
            id: Some(
                turn_id
                    .map(|turn_id| format!("model-safety-buffering:{turn_id}"))
                    .unwrap_or_else(|| "model-safety-buffering".to_string()),
            ),
            label: "model safety buffering".to_string(),
            data: serde_json::json!({
                "message": text,
                "event": params,
            }),
        },
    );
    true
}

fn apply_live_deprecation_notice(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(summary) = params
        .get("summary")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|summary| !summary.is_empty())
    else {
        return false;
    };
    let details = params
        .get("details")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|details| !details.is_empty());
    let turn = live_diagnostic_turn_mut(snapshot);
    upsert_turn_item(
        turn,
        ThreadItem::Raw {
            id: Some(format!("deprecation-notice:{summary}")),
            label: "deprecation notice".to_string(),
            data: serde_json::json!({
                "message": summary,
                "details": details,
                "event": params,
            }),
        },
    );
    true
}

fn apply_live_thread_started_to_snapshot(
    snapshot: &mut LiveThreadSnapshot,
    frame: &app_server::AppServerPushedFrame,
) -> bool {
    let Some(thread) = frame.params.get("thread") else {
        return false;
    };
    let mut changed = false;
    let preview = thread
        .get("preview")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let title = conversation_title_from_name_or_preview(
        thread.get("name").and_then(serde_json::Value::as_str),
        preview,
    );
    if snapshot.title.as_deref() != Some(title.as_str()) {
        snapshot.title = Some(title);
        changed = true;
    }
    let status = app_server::thread_status_label(&thread["status"]);
    if !status.is_empty() && snapshot.status.as_deref() != Some(status.as_str()) {
        snapshot.status = Some(status);
        changed = true;
    }
    let cwd = thread
        .get("cwd")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string);
    if cwd.is_some() && snapshot.cwd != cwd {
        snapshot.cwd = cwd;
        changed = true;
    }
    changed
}

fn apply_live_thread_goal_updated(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(goal) = params.get("goal") else {
        return false;
    };
    let turn_id = non_empty_param(params, "turnId");
    let item_id = turn_id
        .map(|turn_id| format!("thread-goal:{turn_id}"))
        .or_else(|| {
            non_empty_param(params, "threadId").map(|thread_id| format!("thread-goal:{thread_id}"))
        })
        .unwrap_or_else(|| "thread-goal".to_string());
    upsert_live_raw_item(
        snapshot,
        turn_id,
        false,
        item_id,
        "thread goal",
        serde_json::json!({
            "goal": goal,
            "event": params,
        }),
    )
}

fn apply_live_thread_goal_cleared(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let turn_id = non_empty_param(params, "turnId");
    let item_id = turn_id
        .map(|turn_id| format!("thread-goal-cleared:{turn_id}"))
        .or_else(|| {
            non_empty_param(params, "threadId")
                .map(|thread_id| format!("thread-goal-cleared:{thread_id}"))
        })
        .unwrap_or_else(|| "thread-goal-cleared".to_string());
    upsert_live_raw_item(
        snapshot,
        turn_id,
        false,
        item_id,
        "thread goal cleared",
        params.clone(),
    )
}

fn apply_live_thread_settings_updated(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(settings) = params.get("settings") else {
        return false;
    };
    let item_id = non_empty_param(params, "threadId")
        .map(|thread_id| format!("thread-settings:{thread_id}"))
        .unwrap_or_else(|| "thread-settings".to_string());
    upsert_live_raw_item(
        snapshot,
        None,
        false,
        item_id,
        "thread settings",
        serde_json::json!({
            "settings": settings,
            "event": params,
        }),
    )
}

fn apply_live_thread_token_usage_updated(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(token_usage) = params.get("tokenUsage").or_else(|| params.get("usage")) else {
        return false;
    };
    let turn_id = non_empty_param(params, "turnId");
    let item_id = turn_id
        .map(|turn_id| format!("thread-token-usage:{turn_id}"))
        .or_else(|| {
            non_empty_param(params, "threadId")
                .map(|thread_id| format!("thread-token-usage:{thread_id}"))
        })
        .unwrap_or_else(|| "thread-token-usage".to_string());
    upsert_live_raw_item(
        snapshot,
        turn_id,
        false,
        item_id,
        "thread token usage",
        serde_json::json!({
            "tokenUsage": token_usage,
            "event": params,
        }),
    )
}

fn apply_live_hook_notification(
    snapshot: &mut LiveThreadSnapshot,
    method: &str,
    params: &serde_json::Value,
) -> bool {
    let Some(run) = params.get("run") else {
        return false;
    };
    let turn_id = non_empty_param(params, "turnId");
    let run_id = run
        .get("id")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .unwrap_or(method);
    let status = if method == "hook/started" {
        "started"
    } else {
        "completed"
    };
    upsert_live_raw_item(
        snapshot,
        turn_id,
        method == "hook/started",
        format!("hook:{run_id}"),
        "hook",
        serde_json::json!({
            "status": status,
            "run": run,
            "event": params,
        }),
    )
}

fn apply_live_auto_approval_review(
    snapshot: &mut LiveThreadSnapshot,
    method: &str,
    params: &serde_json::Value,
) -> bool {
    let Some(review_id) = non_empty_param(params, "reviewId") else {
        return false;
    };
    let status = if method == "item/autoApprovalReview/started" {
        "started"
    } else {
        "completed"
    };
    upsert_live_raw_item(
        snapshot,
        non_empty_param(params, "turnId"),
        method == "item/autoApprovalReview/started",
        format!("auto-approval-review:{review_id}"),
        "auto approval review",
        serde_json::json!({
            "status": status,
            "event": params,
        }),
    )
}

fn apply_live_raw_response_item_completed(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let turn_id = non_empty_param(params, "turnId");
    if let Some(mut item) = params.get("item").and_then(app_server::item_from_value) {
        apply_live_item_status(&mut item, "item/completed");
        let turn = ensure_live_inactive_turn(snapshot, turn_id);
        upsert_turn_item(turn, item);
        return true;
    }
    let item_id = params
        .get("item")
        .and_then(|item| item.get("id"))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(|id| format!("raw-response-item:{id}"))
        .unwrap_or_else(|| "raw-response-item".to_string());
    upsert_live_raw_item(
        snapshot,
        turn_id,
        false,
        item_id,
        "raw response item",
        params.clone(),
    )
}

fn apply_live_fuzzy_file_search_session_updated(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(session_id) = non_empty_param(params, "sessionId") else {
        return false;
    };
    upsert_live_raw_item(
        snapshot,
        None,
        false,
        format!("fuzzy-file-search:{session_id}"),
        "fuzzy file search",
        serde_json::json!({
            "status": "updated",
            "event": params,
        }),
    )
}

fn apply_live_fuzzy_file_search_session_completed(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
) -> bool {
    let Some(session_id) = non_empty_param(params, "sessionId") else {
        return false;
    };
    upsert_live_raw_item(
        snapshot,
        None,
        false,
        format!("fuzzy-file-search:{session_id}"),
        "fuzzy file search",
        serde_json::json!({
            "status": "completed",
            "event": params,
        }),
    )
}

fn upsert_live_raw_item(
    snapshot: &mut LiveThreadSnapshot,
    turn_id: Option<&str>,
    active: bool,
    id: String,
    label: &str,
    data: serde_json::Value,
) -> bool {
    let turn = if active {
        let Some(turn) = ensure_live_turn(snapshot, turn_id) else {
            return false;
        };
        mark_turn_active(turn);
        turn
    } else {
        ensure_live_inactive_turn(snapshot, turn_id)
    };
    upsert_turn_item(
        turn,
        ThreadItem::Raw {
            id: Some(id),
            label: label.to_string(),
            data,
        },
    );
    true
}

fn apply_live_item_snapshot(
    snapshot: &mut LiveThreadSnapshot,
    params: &serde_json::Value,
    method: &str,
) -> bool {
    let Some(mut item) = params.get("item").and_then(app_server::item_from_value) else {
        return false;
    };
    apply_live_item_status(&mut item, method);
    let turn_id = params.get("turnId").and_then(serde_json::Value::as_str);
    let keeps_turn_active = matches!(method, "item/started" | "item/updated");
    if keeps_turn_active {
        snapshot.status = Some("active".to_string());
    }
    match item {
        ThreadItem::UserMessage { content, .. } => {
            let Some(turn) = ensure_live_turn(snapshot, turn_id) else {
                return false;
            };
            if keeps_turn_active {
                mark_turn_active(turn);
            }
            if should_promote_user_message_to_turn(turn) {
                turn.user_message = Some(types::user_input_text(&content));
                turn.user_inputs = content;
            } else if user_message_matches_turn(turn, &content) {
                if turn.user_inputs.is_empty() && !content.is_empty() {
                    turn.user_inputs = content;
                }
            } else if !turn.items.iter().any(|existing| {
                matches!(
                    existing,
                    ThreadItem::UserMessage {
                        content: existing_content,
                        ..
                    } if existing_content == &content
                )
            }) {
                turn.items.push(ThreadItem::UserMessage {
                    id: params
                        .get("item")
                        .and_then(|item| item.get("id"))
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("user-message")
                        .to_string(),
                    client_id: params
                        .get("item")
                        .and_then(|item| item.get("clientId"))
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string),
                    content,
                });
            }
            true
        }
        item => {
            let Some(turn) = ensure_live_turn(snapshot, turn_id) else {
                return false;
            };
            if keeps_turn_active {
                mark_turn_active(turn);
            }
            upsert_turn_item(turn, item);
            true
        }
    }
}

fn should_promote_user_message_to_turn(turn: &Turn) -> bool {
    turn.user_message.is_none()
        && turn.user_inputs.is_empty()
        && !turn
            .items
            .iter()
            .any(|item| matches!(item, ThreadItem::AgentMessage { .. }))
}

fn user_message_matches_turn(turn: &Turn, content: &[UserInput]) -> bool {
    turn.user_message
        .as_deref()
        .is_some_and(|message| message == user_input_text(content))
}

fn apply_live_item_status(item: &mut ThreadItem, method: &str) {
    let status = match method {
        "item/started" | "item/updated" => "running",
        "item/completed" => "completed",
        _ => return,
    };
    match item {
        ThreadItem::CommandExecution {
            status: item_status,
            ..
        }
        | ThreadItem::McpToolCall {
            status: item_status,
            ..
        }
        | ThreadItem::DynamicToolCall {
            status: item_status,
            ..
        } => {
            if method == "item/completed" || item_status.trim().is_empty() {
                *item_status = status.to_string();
            }
        }
        ThreadItem::WebSearch {
            status: item_status,
            ..
        } => {
            *item_status = status.to_string();
        }
        _ => {}
    }
}

fn normalized_turn_status_key(status: &str) -> String {
    status.trim().to_ascii_lowercase().replace(['-', '_'], " ")
}

fn ensure_live_turn<'a>(
    snapshot: &'a mut LiveThreadSnapshot,
    turn_id: Option<&str>,
) -> Option<&'a mut Turn> {
    if let Some(turn_id) = turn_id {
        if let Some(index) = snapshot
            .turns
            .iter()
            .position(|turn| turn.turn_id.as_deref() == Some(turn_id))
        {
            return snapshot.turns.get_mut(index);
        }
        snapshot.turns.push(Turn {
            user_message: None,
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some(turn_id.to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(now_millis()),
        });
        return snapshot.turns.last_mut();
    }
    if snapshot.turns.is_empty() {
        snapshot.turns.push(Turn {
            user_message: None,
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: None,
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(now_millis()),
        });
    }
    snapshot.turns.last_mut()
}

fn ensure_incremental_live_turn<'a>(
    snapshot: &'a mut LiveThreadSnapshot,
    turn_id: Option<&str>,
) -> Option<&'a mut Turn> {
    if let Some(turn_id) = turn_id {
        if incremental_turn_is_closed(snapshot, turn_id) {
            return None;
        }
    }
    ensure_live_turn(snapshot, turn_id)
}

fn incremental_turn_is_closed(snapshot: &LiveThreadSnapshot, turn_id: &str) -> bool {
    let Some(index) = snapshot
        .turns
        .iter()
        .position(|turn| turn.turn_id.as_deref() == Some(turn_id))
    else {
        return false;
    };
    let turn = &snapshot.turns[index];
    if turn.active_started_at_ms.is_some() {
        return false;
    }
    let latest_turn = index + 1 == snapshot.turns.len();
    let latest_active_turn = latest_turn
        && (live_thread_status_is_active(snapshot.status.as_deref())
            || latest_turn_is_pending_stream_placeholder(turn));
    if latest_active_turn {
        return false;
    }
    true
}

fn latest_turn_is_pending_stream_placeholder(turn: &Turn) -> bool {
    turn.status.is_none() && turn.work_duration_ms.is_none() && turn.items.is_empty()
}

fn live_thread_status_is_active(status: Option<&str>) -> bool {
    status
        .map(normalized_turn_status_key)
        .is_some_and(|status| {
            status == "active"
                || status == "inprogress"
                || status == "in progress"
                || status == "running"
                || status == "waiting on approval"
                || status == "waiting on input"
        })
}

fn ensure_live_inactive_turn<'a>(
    snapshot: &'a mut LiveThreadSnapshot,
    turn_id: Option<&str>,
) -> &'a mut Turn {
    if let Some(turn_id) = turn_id {
        if let Some(index) = snapshot
            .turns
            .iter()
            .position(|turn| turn.turn_id.as_deref() == Some(turn_id))
        {
            return &mut snapshot.turns[index];
        }
        snapshot.turns.push(Turn {
            user_message: None,
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some(turn_id.to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        });
        return snapshot
            .turns
            .last_mut()
            .expect("inactive turn exists after push");
    }
    live_diagnostic_turn_mut(snapshot)
}

fn mark_turn_active(turn: &mut Turn) {
    if turn.active_started_at_ms.is_none() {
        turn.active_started_at_ms = Some(now_millis());
    }
}

fn agent_message_item_mut<'a>(turn: &'a mut Turn, item_id: &str) -> &'a mut ThreadItem {
    if let Some(index) = turn
        .items
        .iter()
        .position(|item| item_id_matches(item, item_id))
    {
        return &mut turn.items[index];
    }
    turn.items.push(ThreadItem::AgentMessage {
        id: item_id.to_string(),
        text: String::new(),
        phase: Some("finalAnswer".to_string()),
    });
    turn.items.last_mut().expect("agent item just pushed")
}

fn plan_item_mut<'a>(turn: &'a mut Turn, item_id: &str) -> &'a mut ThreadItem {
    if let Some(index) = turn
        .items
        .iter()
        .position(|item| item_id_matches(item, item_id))
    {
        return &mut turn.items[index];
    }
    turn.items.push(ThreadItem::Plan {
        id: item_id.to_string(),
        text: String::new(),
    });
    turn.items.last_mut().expect("plan item just pushed")
}

fn reasoning_item_mut<'a>(turn: &'a mut Turn, item_id: &str) -> &'a mut ThreadItem {
    if let Some(index) = turn
        .items
        .iter()
        .position(|item| item_id_matches(item, item_id))
    {
        return &mut turn.items[index];
    }
    turn.items.push(ThreadItem::Reasoning {
        id: item_id.to_string(),
        summary: Vec::new(),
        content: Vec::new(),
    });
    turn.items.last_mut().expect("reasoning item just pushed")
}

fn command_execution_item_mut<'a>(turn: &'a mut Turn, item_id: &str) -> &'a mut ThreadItem {
    if let Some(index) = turn
        .items
        .iter()
        .position(|item| item_id_matches(item, item_id))
    {
        return &mut turn.items[index];
    }
    turn.items.push(ThreadItem::CommandExecution {
        id: item_id.to_string(),
        command: String::new(),
        cwd: None,
        status: "running".to_string(),
        output: Some(String::new()),
        exit_code: None,
        duration_ms: None,
    });
    turn.items.last_mut().expect("command item just pushed")
}

fn upsert_turn_item(turn: &mut Turn, item: ThreadItem) {
    if let ThreadItem::UserMessage { content, .. } = &item {
        if should_promote_user_message_to_turn(turn) {
            turn.user_message = Some(user_input_text(content));
            turn.user_inputs = content.clone();
            return;
        }
        if user_message_matches_turn(turn, content) {
            if turn.user_inputs.is_empty() && !content.is_empty() {
                turn.user_inputs = content.clone();
            }
            return;
        }
        if turn.items.iter().any(|existing| {
            item_matches_incoming(existing, &item, thread_item_id(&item).unwrap_or(""))
        }) {
            return;
        }
        if turn.items.iter().any(|existing| {
            matches!(
                existing,
                ThreadItem::UserMessage {
                    content: existing_content,
                    ..
                } if existing_content == content
            )
        }) {
            return;
        }
        if turn.user_inputs.is_empty() && !content.is_empty() {
            turn.user_inputs = content.clone();
        }
        if turn
            .user_inputs
            .iter()
            .all(|input| matches!(input, UserInput::Text { text, .. } if text.is_empty()))
            && !content.is_empty()
        {
            turn.user_inputs = content.clone();
        }
    }
    if let Some(item_id) = thread_item_id(&item) {
        if let Some(index) = turn
            .items
            .iter()
            .position(|existing| item_matches_incoming(existing, &item, item_id))
        {
            turn.items[index] = item;
            return;
        }
    }
    if let Some(index) = turn
        .items
        .iter()
        .position(|existing| steering_item_matches(existing, &item))
    {
        turn.items[index] = item;
        return;
    }
    turn.items.push(item);
}

fn item_matches_incoming(existing: &ThreadItem, incoming: &ThreadItem, incoming_id: &str) -> bool {
    if thread_item_id(existing) != Some(incoming_id) {
        return false;
    }
    matches!(
        (existing, incoming),
        (
            ThreadItem::SteeringUserMessage { .. },
            ThreadItem::SteeringUserMessage { .. }
        ) | (ThreadItem::Steered { .. }, ThreadItem::Steered { .. })
    ) || !matches!(
        existing,
        ThreadItem::SteeringUserMessage { .. } | ThreadItem::Steered { .. }
    ) && !matches!(
        incoming,
        ThreadItem::SteeringUserMessage { .. } | ThreadItem::Steered { .. }
    )
}

fn item_id_matches(item: &ThreadItem, item_id: &str) -> bool {
    thread_item_id(item) == Some(item_id)
}

fn thread_item_id(item: &ThreadItem) -> Option<&str> {
    match item {
        ThreadItem::UserMessage { id, .. }
        | ThreadItem::SteeringUserMessage { id, .. }
        | ThreadItem::Steered { id }
        | ThreadItem::HookPrompt { id, .. }
        | ThreadItem::AgentMessage { id, .. }
        | ThreadItem::Reasoning { id, .. }
        | ThreadItem::Plan { id, .. }
        | ThreadItem::CommandExecution { id, .. }
        | ThreadItem::FileChange { id, .. }
        | ThreadItem::McpToolCall { id, .. }
        | ThreadItem::DynamicToolCall { id, .. }
        | ThreadItem::WebSearch { id, .. }
        | ThreadItem::Sleep { id, .. }
        | ThreadItem::ImageView { id, .. }
        | ThreadItem::ImageGeneration { id, .. }
        | ThreadItem::CollabAgentToolCall { id, .. }
        | ThreadItem::SubAgentActivity { id, .. }
        | ThreadItem::LifecycleNotice { id, .. }
        | ThreadItem::EnteredReviewMode { id, .. }
        | ThreadItem::ExitedReviewMode { id, .. } => Some(id.as_str()),
        ThreadItem::ContextCompaction { id } => Some(id.as_str()),
        ThreadItem::Raw { id, .. } => id.as_deref(),
    }
}

async fn respond_to_stream_requests(frames: &[app_server::AppServerPushedFrame]) {
    for action in app_server::auto_response_actions_from_frames(frames) {
        let _ = app_server::respond_to_pending_request(action).await;
    }
}

fn stream_frames_end_turn(frames: &[app_server::AppServerPushedFrame]) -> bool {
    frames.iter().any(|frame| frame.method == "turn/completed")
}

fn live_refresh_should_continue(active_thread_id: &str, _selected_thread_id: Option<&str>) -> bool {
    !active_thread_id.trim().is_empty()
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn sanitize_thread_cache(conversations: &[ConversationSummary]) -> Vec<ConversationSummary> {
    let mut seen_ids = BTreeSet::new();
    conversations
        .iter()
        .filter_map(|conversation| {
            let id = sanitize_cache_text(
                &conversation.id,
                MAX_THREAD_CACHE_ID_CHARS,
                CacheTextMode::SingleLine,
            );
            if id.is_empty() {
                return None;
            }
            if !seen_ids.insert(id.clone()) {
                return None;
            }
            Some(ConversationSummary {
                id,
                title: sanitize_cache_text(
                    &conversation.title,
                    MAX_THREAD_CACHE_TITLE_CHARS,
                    CacheTextMode::SingleLine,
                ),
                preview: sanitize_cache_text(
                    &conversation.preview,
                    MAX_THREAD_CACHE_PREVIEW_CHARS,
                    CacheTextMode::SingleLine,
                ),
                cwd: sanitize_cache_text(
                    &conversation.cwd,
                    MAX_THREAD_CACHE_CWD_CHARS,
                    CacheTextMode::SingleLine,
                ),
                updated_at: conversation.updated_at,
                status: sanitize_cache_text(
                    &conversation.status,
                    MAX_THREAD_CACHE_STATUS_CHARS,
                    CacheTextMode::SingleLine,
                ),
            })
        })
        .take(MAX_THREAD_CACHE_ENTRIES)
        .collect()
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn decode_thread_cache_payload(raw: &str) -> ThreadCacheDecode {
    if raw.len() > MAX_THREAD_CACHE_STORAGE_BYTES {
        return ThreadCacheDecode {
            conversations: Vec::new(),
            action: ThreadCacheStorageAction::Remove,
        };
    }
    let Ok(conversations) = serde_json::from_str::<Vec<ConversationSummary>>(raw) else {
        return ThreadCacheDecode {
            conversations: Vec::new(),
            action: ThreadCacheStorageAction::Remove,
        };
    };
    let (sanitized, canonical) = encode_thread_cache_payload(&conversations);
    let action = if canonical == raw {
        ThreadCacheStorageAction::Keep
    } else if sanitized.is_empty() && !conversations.is_empty() {
        ThreadCacheStorageAction::Remove
    } else {
        ThreadCacheStorageAction::Rewrite(canonical)
    };
    ThreadCacheDecode {
        conversations: sanitized,
        action,
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn encode_thread_cache_payload(
    conversations: &[ConversationSummary],
) -> (Vec<ConversationSummary>, String) {
    let mut sanitized = sanitize_thread_cache(conversations);
    loop {
        let payload = serde_json::to_string(&sanitized).unwrap_or_else(|_| "[]".to_string());
        if payload.len() <= MAX_THREAD_CACHE_STORAGE_BYTES || sanitized.is_empty() {
            return (sanitized, payload);
        }
        sanitized.pop();
    }
}

fn remember_recent_model(recent_models: &[String], model: &str) -> Vec<String> {
    let mut next = Vec::with_capacity(recent_models.len() + 1);
    next.push(model.to_string());
    next.extend(recent_models.iter().cloned());
    sanitize_recent_models(&next)
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn decode_recent_models_payload(raw: &str) -> Vec<String> {
    let Ok(models) = serde_json::from_str::<Vec<String>>(raw) else {
        return Vec::new();
    };
    sanitize_recent_models(&models)
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn encode_recent_models_payload(models: &[String]) -> String {
    serde_json::to_string(&sanitize_recent_models(models)).unwrap_or_else(|_| "[]".to_string())
}

fn sanitize_recent_models(models: &[String]) -> Vec<String> {
    let mut seen_models = BTreeSet::new();
    models
        .iter()
        .filter_map(|model| {
            let model =
                sanitize_cache_text(model, MAX_RECENT_MODEL_CHARS, CacheTextMode::SingleLine);
            if model.is_empty() || !seen_models.insert(model.clone()) {
                return None;
            }
            Some(model)
        })
        .take(MAX_RECENT_MODELS)
        .collect()
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CacheTextMode {
    SingleLine,
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn sanitize_cache_text(value: &str, max_chars: usize, _mode: CacheTextMode) -> String {
    let mut sanitized = String::new();
    let mut previous_was_space = false;
    let mut char_count = 0;
    for ch in value.trim().chars() {
        let ch = if ch.is_control() || ch.is_whitespace() {
            ' '
        } else {
            ch
        };
        if ch == ' ' {
            if previous_was_space {
                continue;
            }
            previous_was_space = true;
        } else {
            previous_was_space = false;
        }
        if char_count >= max_chars {
            break;
        }
        sanitized.push(ch);
        char_count += 1;
    }
    sanitized.trim().to_string()
}

#[cfg(target_arch = "wasm32")]
fn load_thread_cache() -> Vec<ConversationSummary> {
    let Some(window) = web_sys::window() else {
        return Vec::new();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return Vec::new();
    };
    let _ = storage.remove_item(LEGACY_THREAD_CACHE_STORAGE_KEY);
    let Ok(Some(raw)) = storage.get_item(THREAD_CACHE_STORAGE_KEY) else {
        return Vec::new();
    };
    let decoded = decode_thread_cache_payload(&raw);
    match &decoded.action {
        ThreadCacheStorageAction::Keep => {}
        ThreadCacheStorageAction::Rewrite(canonical) => {
            let _ = storage.set_item(THREAD_CACHE_STORAGE_KEY, canonical);
        }
        ThreadCacheStorageAction::Remove => {
            let _ = storage.remove_item(THREAD_CACHE_STORAGE_KEY);
        }
    }
    decoded.conversations
}

#[cfg(not(target_arch = "wasm32"))]
fn load_thread_cache() -> Vec<ConversationSummary> {
    Vec::new()
}

#[cfg(target_arch = "wasm32")]
fn save_thread_cache(conversations: &[ConversationSummary]) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let (_, payload) = encode_thread_cache_payload(conversations);
            let _ = storage.set_item(THREAD_CACHE_STORAGE_KEY, &payload);
            let _ = storage.remove_item(LEGACY_THREAD_CACHE_STORAGE_KEY);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn save_thread_cache(_conversations: &[ConversationSummary]) {}

fn sanitize_thread_project_assignments(
    assignments: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    assignments
        .iter()
        .filter_map(|(thread_id, cwd)| {
            let thread_id = thread_id.trim();
            let cwd = cwd.trim();
            if thread_id.is_empty() || cwd.is_empty() {
                return None;
            }
            Some((thread_id.to_string(), cwd.to_string()))
        })
        .take(MAX_THREAD_PROJECT_ASSIGNMENTS)
        .collect()
}

#[cfg(target_arch = "wasm32")]
fn load_thread_project_assignments() -> BTreeMap<String, String> {
    let Some(window) = web_sys::window() else {
        return BTreeMap::new();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return BTreeMap::new();
    };
    let Ok(Some(raw)) = storage.get_item(THREAD_PROJECT_ASSIGNMENTS_STORAGE_KEY) else {
        return BTreeMap::new();
    };
    let Ok(assignments) = serde_json::from_str(&raw) else {
        let _ = storage.remove_item(THREAD_PROJECT_ASSIGNMENTS_STORAGE_KEY);
        return BTreeMap::new();
    };
    sanitize_thread_project_assignments(&assignments)
}

#[cfg(not(target_arch = "wasm32"))]
fn load_thread_project_assignments() -> BTreeMap<String, String> {
    BTreeMap::new()
}

#[cfg(target_arch = "wasm32")]
fn save_thread_project_assignments(assignments: &BTreeMap<String, String>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return;
    };
    let sanitized = sanitize_thread_project_assignments(assignments);
    if let Ok(payload) = serde_json::to_string(&sanitized) {
        let _ = storage.set_item(THREAD_PROJECT_ASSIGNMENTS_STORAGE_KEY, &payload);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn save_thread_project_assignments(_assignments: &BTreeMap<String, String>) {}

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
fn load_recent_models() -> Vec<String> {
    let Some(window) = web_sys::window() else {
        return Vec::new();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return Vec::new();
    };
    let Ok(Some(raw)) = storage.get_item(RECENT_MODELS_STORAGE_KEY) else {
        return Vec::new();
    };
    decode_recent_models_payload(&raw)
}

#[cfg(not(target_arch = "wasm32"))]
fn load_recent_models() -> Vec<String> {
    Vec::new()
}

#[cfg(target_arch = "wasm32")]
fn save_recent_models(models: &[String]) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let payload = encode_recent_models_payload(models);
            let _ = storage.set_item(RECENT_MODELS_STORAGE_KEY, &payload);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn save_recent_models(_models: &[String]) {}

#[cfg(target_arch = "wasm32")]
fn load_selected_effort() -> String {
    let Some(window) = web_sys::window() else {
        return DEFAULT_EFFORT.to_string();
    };
    let Ok(Some(storage)) = window.local_storage() else {
        return DEFAULT_EFFORT.to_string();
    };
    storage
        .get_item(SELECTED_EFFORT_STORAGE_KEY)
        .ok()
        .flatten()
        .filter(|effort| !effort.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_EFFORT.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn load_selected_effort() -> String {
    DEFAULT_EFFORT.to_string()
}

#[cfg(target_arch = "wasm32")]
fn save_selected_effort(effort: &str) {
    let effort = effort.trim();
    if effort.is_empty() {
        return;
    }
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item(SELECTED_EFFORT_STORAGE_KEY, effort);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn save_selected_effort(_effort: &str) {}

#[cfg(target_arch = "wasm32")]
fn initial_route_from_url() -> InitialRoute {
    let Some(window) = web_sys::window() else {
        return route_from_path_and_search("/", "");
    };
    let location = window.location();
    let path = location.pathname().unwrap_or_else(|_| "/".to_string());
    let search = location.search().unwrap_or_default();
    route_from_path_and_search(&path, &search)
}

#[cfg(not(target_arch = "wasm32"))]
fn initial_route_from_url() -> InitialRoute {
    let Some(context) = dioxus::fullstack::FullstackContext::current() else {
        return route_from_path_and_search("/", "");
    };
    let parts = context.parts_mut();
    route_from_path_and_search(parts.uri.path(), parts.uri.query().unwrap_or_default())
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn initial_thread_id_from_url() -> Option<String> {
    initial_route_from_url().thread_id
}

fn route_from_path_and_search(path: &str, search: &str) -> InitialRoute {
    if let Some(replay) = replay_route_from_path_and_search(path, search) {
        return InitialRoute {
            thread_id: Some(replay_thread_id(&replay.name)),
            replay: Some(replay),
        };
    }
    InitialRoute {
        thread_id: thread_id_from_path(path).or_else(|| thread_id_from_search(search)),
        replay: None,
    }
}

fn thread_id_from_path(path: &str) -> Option<String> {
    let parts = path.trim().trim_matches('/').split('/').collect::<Vec<_>>();
    match parts.as_slice() {
        ["c", thread_id] if !thread_id.trim().is_empty() => Some((*thread_id).to_string()),
        _ => None,
    }
}

fn replay_route_from_path_and_search(path: &str, search: &str) -> Option<ReplayRoute> {
    let parts = path.trim().trim_matches('/').split('/').collect::<Vec<_>>();
    let ["replay", rest @ ..] = parts.as_slice() else {
        return None;
    };
    let speed = replay_speed_from_search(search);
    match rest {
        [name] if !name.trim().is_empty() => Some(ReplayRoute {
            name: (*name).to_string(),
            speed,
            error: None,
        }),
        [] | [""] => Some(ReplayRoute {
            name: "missing-replay".to_string(),
            speed,
            error: Some("Replay URL is missing a replay name.".to_string()),
        }),
        [name, ..] if !name.trim().is_empty() => Some(ReplayRoute {
            name: (*name).to_string(),
            speed,
            error: Some(format!("Invalid replay route: {path}")),
        }),
        _ => Some(ReplayRoute {
            name: "invalid-replay".to_string(),
            speed,
            error: Some(format!("Invalid replay route: {path}")),
        }),
    }
}

fn replay_speed_from_search(search: &str) -> f64 {
    query_param(search, "speed")
        .and_then(|speed| speed.parse::<f64>().ok())
        .filter(|speed| speed.is_finite() && *speed > 0.0)
        .unwrap_or(1.0)
}

fn replay_thread_id(name: &str) -> String {
    name.to_string()
}

fn replay_title(name: &str) -> String {
    format!("Replay: {name}")
}

#[cfg(target_arch = "wasm32")]
fn thread_id_from_search(search: &str) -> Option<String> {
    query_param(search, "thread")
}

#[cfg(not(target_arch = "wasm32"))]
fn thread_id_from_search(search: &str) -> Option<String> {
    query_param(search, "thread")
}

fn query_param(search: &str, expected_key: &str) -> Option<String> {
    search
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(key, value)| {
            (key == expected_key && !value.trim().is_empty()).then(|| value.to_string())
        })
}

#[cfg(target_arch = "wasm32")]
fn sync_current_url_thread_id_once(
    mut synced: Signal<bool>,
    mut selected_thread_id: Signal<Option<String>>,
    mut new_chat_active: Signal<bool>,
) {
    if synced() {
        return;
    }
    synced.set(true);
    let url_thread_id = initial_thread_id_from_url();
    let selected = selected_thread_id.read().clone();
    if should_apply_initial_url_thread_id(
        selected.as_deref(),
        url_thread_id.as_deref(),
        new_chat_active(),
    ) {
        selected_thread_id.set(url_thread_id);
        new_chat_active.set(false);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sync_current_url_thread_id_once(
    _synced: Signal<bool>,
    _selected_thread_id: Signal<Option<String>>,
    _new_chat_active: Signal<bool>,
) {
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn should_apply_initial_url_thread_id(
    selected_thread_id: Option<&str>,
    url_thread_id: Option<&str>,
    new_chat_active: bool,
) -> bool {
    if new_chat_active || selected_thread_id == Some(NEW_CHAT_THREAD_ID) {
        return false;
    }
    let Some(url_thread_id) = url_thread_id else {
        return false;
    };
    let url_thread_id = url_thread_id.trim();
    !url_thread_id.is_empty() && selected_thread_id != Some(url_thread_id)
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
    let current_path = window.location().pathname().unwrap_or_default();
    let current_search = window.location().search().unwrap_or_default();
    let Some(url) = thread_url_for_selection(&current_path, &current_search, thread_id) else {
        return;
    };
    let _ = history.push_state_with_url(&JsValue::NULL, "", Some(&url));
    crate::platform::scroll_conversation_to_bottom();
    crate::platform::focus_prompt();
}

#[cfg(not(target_arch = "wasm32"))]
fn push_thread_id_to_url(_thread_id: Option<&str>) {}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn thread_url_for_selection(
    current_path: &str,
    current_search: &str,
    thread_id: Option<&str>,
) -> Option<String> {
    if replay_route_from_path_and_search(current_path, current_search).is_some() {
        return None;
    }
    let url = thread_id
        .filter(|thread_id| *thread_id != NEW_CHAT_THREAD_ID)
        .map(|thread_id| format!("/c/{thread_id}"))
        .unwrap_or_else(|| "/".to_string());
    if current_search.is_empty() && current_path == url {
        None
    } else {
        Some(url)
    }
}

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

fn should_auto_select_thread(
    selected_thread_id: Option<&str>,
    new_chat_active: bool,
    protected_selection: bool,
    searching_sidebar: bool,
    thread_list: Option<&[ConversationSummary]>,
) -> bool {
    if new_chat_active {
        return false;
    }
    if protected_selection {
        return false;
    }
    if searching_sidebar {
        return false;
    }
    selected_thread_id.is_none() && thread_list.is_some()
}

fn protected_thread_is_listed(
    protected_thread_id: Option<&str>,
    thread_list: &[ConversationSummary],
) -> bool {
    protected_thread_id
        .map(|protected_id| {
            thread_list
                .iter()
                .any(|thread| thread.id.as_str() == protected_id)
        })
        .unwrap_or(false)
}

fn thread_resource_matches(
    payload: &ThreadResourcePayload,
    selected_thread_id: Option<&str>,
) -> bool {
    payload.0.as_deref() == selected_thread_id
}

#[cfg(test)]
mod hooks_test;
#[cfg(test)]
#[path = "main_test.rs"]
mod main_test;
#[cfg(test)]
mod perf_test;
