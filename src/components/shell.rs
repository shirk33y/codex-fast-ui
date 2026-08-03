use super::sidebar::{dom_id_suffix, ConversationActionsMenu, Sidebar};
use crate::components::composer::{
    estimate_context_usage, Composer, ComposerPopupSelect, PromptSubmission, SelectChoice,
};
use crate::platform;
use crate::types::{
    user_input_text, ConversationSummary, ModelSummary, PendingAppRequest, PendingAppRequestKind,
    PendingRequestAction, PendingRequestResponse, PendingUserInputAnswer, ThreadItem, Turn,
    UserInput,
};
use dioxus::html::Key;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use gloo_timers::callback::Interval;
#[cfg(target_arch = "wasm32")]
use js_sys::Date;
use std::collections::HashMap;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
use std::hash::{DefaultHasher, Hash, Hasher};
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_arch = "wasm32")]
const STATUS_TIME_REFRESH_MS: u32 = 1_000;

#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum AppNoticeTone {
    Info,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppNotice {
    pub message: String,
    pub tone: AppNoticeTone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopTurnAction {
    pub thread_id: String,
    pub turn_id: String,
}

fn composer_prompt_key(
    selected_thread_id: Option<&str>,
    new_chat_active: bool,
    selected_project_cwd: Option<&str>,
) -> String {
    if new_chat_active || selected_thread_id == Some("new-chat") {
        return selected_project_cwd
            .filter(|cwd| !cwd.trim().is_empty())
            .map(|cwd| format!("new-chat:{cwd}"))
            .unwrap_or_else(|| "new-chat".to_string());
    }

    selected_thread_id
        .filter(|thread_id| !thread_id.trim().is_empty())
        .map(|thread_id| format!("thread:{thread_id}"))
        .unwrap_or_else(|| "local-fixture".to_string())
}

fn show_centered_composer(
    no_visible_turns: bool,
    error: Option<&str>,
    list_error: Option<&str>,
    new_chat_active: bool,
    selected_thread_id: Option<&str>,
) -> bool {
    no_visible_turns
        && error.is_none()
        && list_error.is_none()
        && (new_chat_active || selected_thread_id == Some("new-chat"))
}

/// Main layout: sidebar + conversation thread + composer.
#[component]
pub fn AppShell(
    turns: Vec<Turn>,
    title: Option<String>,
    error: Option<String>,
    conversations: Vec<ConversationSummary>,
    selected_thread_id: Option<String>,
    list_error: Option<String>,
    list_loading: bool,
    sidebar_search_query: String,
    models: Vec<ModelSummary>,
    selected_model: String,
    recent_models: Vec<String>,
    selected_effort: String,
    composer_prompt: String,
    thread_status: Option<String>,
    stop_turn: Option<StopTurnAction>,
    composer_status: Option<String>,
    composer_error: Option<String>,
    notice: Option<AppNotice>,
    pending_requests: Vec<PendingAppRequest>,
    sending: bool,
    new_chat_active: bool,
    project_choices: Vec<SelectChoice>,
    selected_project_cwd: Option<String>,
    on_new_chat: EventHandler<Option<String>>,
    on_select_thread: EventHandler<String>,
    on_archive_thread: EventHandler<String>,
    on_rename_thread: EventHandler<(String, String)>,
    on_move_thread: EventHandler<(String, String)>,
    on_sidebar_search: EventHandler<String>,
    on_retry_thread_list: EventHandler<()>,
    on_select_project: EventHandler<String>,
    on_select_model: EventHandler<String>,
    on_select_effort: EventHandler<String>,
    on_composer_prompt_change: EventHandler<String>,
    on_submit_prompt: EventHandler<PromptSubmission>,
    on_stop_turn: EventHandler<StopTurnAction>,
    on_respond_pending_request: EventHandler<PendingRequestAction>,
    mobile_sidebar_open: bool,
    on_mobile_sidebar_open_change: EventHandler<bool>,
) -> Element {
    let visible_turns: Vec<&Turn> = turns
        .iter()
        .filter(|t| t.user_message.is_some() || !t.user_inputs.is_empty() || !t.items.is_empty())
        .collect();
    let conversations_empty = conversations.is_empty();
    let list_error_for_empty = list_error.clone();
    let show_centered_composer = show_centered_composer(
        visible_turns.is_empty(),
        error.as_deref(),
        list_error.as_deref(),
        new_chat_active,
        selected_thread_id.as_deref(),
    );
    let project_selector_label =
        selected_project_label(selected_project_cwd.as_deref(), &project_choices);
    let composer_disabled = composer_is_disabled(error.as_deref(), list_error.as_deref());
    let composer_key = composer_prompt_key(
        selected_thread_id.as_deref(),
        new_chat_active,
        selected_project_cwd.as_deref(),
    );
    let selected_thread_loading = empty_thread_is_loading(
        turns.is_empty(),
        selected_thread_id.as_deref(),
        thread_status.as_deref(),
        list_error_for_empty.as_deref(),
        conversations_empty,
    );
    let header_title = thread_header_title(title, selected_thread_loading);
    let stop_turn_for_escape = stop_turn.clone();
    let mut file_drag_visible = use_signal(|| false);
    let mut file_drag_canceled = use_signal(|| false);
    let mut native_scroll_button_visible = use_signal(|| false);
    let file_drag_visible_now = file_drag_visible();
    let status_now_ms = use_signal(now_millis);
    #[cfg(target_arch = "wasm32")]
    let _status_time_refresh = use_hook({
        let mut status_now_ms = status_now_ms;
        move || {
            Rc::new(Interval::new(STATUS_TIME_REFRESH_MS, move || {
                status_now_ms.set(now_millis());
            }))
        }
    });
    #[cfg(target_arch = "wasm32")]
    use_drop(move || {
        drop(_status_time_refresh);
    });
    let current_time_ms = status_now_ms();
    let native_autoscroll_revision = native_autoscroll_revision(
        selected_thread_id.as_deref(),
        thread_status.as_deref(),
        &turns,
    );
    let native_autoscroll_thread = selected_thread_id.clone().unwrap_or_default();

    rsx! {
        div {
            class: "flex h-screen bg-page text-ink",
            ondragenter: move |event| {
                if !platform::drag_event_has_files(&event) {
                    return;
                }
                event.prevent_default();
                if file_drag_canceled() {
                    return;
                }
                platform::set_file_drop_canceled(false);
                file_drag_visible.set(true);
            },
            ondragover: move |event| {
                if !platform::drag_event_has_files(&event) {
                    return;
                }
                event.prevent_default();
                if !file_drag_canceled() {
                    file_drag_visible.set(true);
                }
            },
            ondragleave: move |event| {
                if !platform::drag_event_has_files(&event) {
                    return;
                }
                event.prevent_default();
                if platform::drag_event_left_window(&event) {
                    file_drag_visible.set(false);
                    file_drag_canceled.set(false);
                    platform::set_file_drop_canceled(false);
                }
            },
            ondrop: move |event| {
                if !platform::drag_event_has_files(&event) {
                    return;
                }
                event.prevent_default();
                file_drag_visible.set(false);
                file_drag_canceled.set(false);
            },
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    if file_drag_visible() {
                        event.prevent_default();
                        file_drag_visible.set(false);
                        file_drag_canceled.set(true);
                        platform::set_file_drop_canceled(true);
                        return;
                    }
                    if let Some(action) = stop_turn_for_escape.clone() {
                        event.prevent_default();
                        on_stop_turn.call(action);
                    }
                }
            },
                if mobile_sidebar_open {
                    button {
                        class: "fixed inset-0 z-30 bg-black/50 lg:hidden",
                        type: "button",
                        aria_label: "Close conversations",
                        "data-testid": "mobile-sidebar-backdrop",
                        onclick: move |_| on_mobile_sidebar_open_change.call(false),
                    }
                }
                Sidebar {
                    conversations,
                    selected_thread_id: selected_thread_id.clone(),
                    list_error,
                    list_loading,
                    search_query: sidebar_search_query,
                    new_chat_active,
                    on_new_chat,
                    on_select_thread,
                    on_archive_thread,
                    on_rename_thread,
                    on_move_thread,
                    on_search: on_sidebar_search,
                    on_retry_list: on_retry_thread_list,
                    mobile_open: mobile_sidebar_open,
                    on_mobile_close: move |_| on_mobile_sidebar_open_change.call(false),
                }

            div { class: "relative flex flex-1 min-w-0 flex-col bg-conversation-shell",
                if let Some(notice) = notice {
                    div {
                        class: "{notice_class(&notice.tone)}",
                        role: "status",
                        "data-testid": "app-notice",
                        "{notice.message}"
                    }
                }
                if let Some(title) = header_title {
                    header { class: "border-b border-line-soft bg-conversation-shell/95 py-1.5",
                        HeaderConversationTitle {
                            title,
                            selected_thread_id: selected_thread_id.clone(),
                            thread_status: thread_status.clone(),
                            on_archive_thread,
                            on_rename_thread,
                            on_mobile_sidebar_open: move |_| on_mobile_sidebar_open_change.call(true),
                        }
                    }
                }
                div { class: "{conversation_body_class()}",
                    main {
                        id: "thread-scroll",
                        class: "{conversation_scroll_class()}",
                        role: "main",
                        aria_label: "Conversation",
                        "data-testid": "conversation-scroll",
                        "data-thread-id": selected_thread_id.as_deref().unwrap_or("new-chat"),
                        onmounted: move |event| {
                            crate::platform::mount_conversation_scroll(
                                event,
                                EventHandler::new(move |visible| {
                                    native_scroll_button_visible.set(visible)
                                }),
                            );
                        },
                        onscroll: move |_| {
                            crate::platform::record_conversation_scroll();
                        },
                        if let Some(err) = error {
                            div { class: "flex h-full items-center justify-center",
                                div { class: "text-sm text-bad bg-panel rounded-lg p-4", "{err}" }
                            }
                        } else if show_centered_composer {
                            div { class: "flex h-full items-center justify-center px-4 py-12",
                                div { class: "w-full max-w-[38rem]",
                                    Composer {
                                        models: models.clone(),
                                        selected_model: selected_model.clone(),
                                        recent_models: recent_models.clone(),
                                        selected_effort: selected_effort.clone(),
                                        draft_key: composer_key.clone(),
                                        prompt_text: composer_prompt.clone(),
                                        context_usage: estimate_context_usage(&turns, Some(200_000)),
                                        sending,
                                        disabled: composer_disabled,
                                        status: composer_status.clone(),
                                        error: composer_error.clone(),
                                        stop_turn: stop_turn.clone(),
                                        file_drag_visible: file_drag_visible_now,
                                        on_select_model,
                                        on_select_effort,
                                        on_prompt_change: on_composer_prompt_change,
                                        on_submit_prompt,
                                        on_stop_turn,
                                        on_file_drag_visible_change: move |visible| {
                                            file_drag_visible.set(visible);
                                            if !visible {
                                                file_drag_canceled.set(false);
                                            }
                                        },
                                    }
                                    if new_chat_active && !project_choices.is_empty() {
                                        ProjectSelector {
                                            choices: project_choices.clone(),
                                            selected_cwd: selected_project_cwd.clone(),
                                            selected_label: project_selector_label.clone(),
                                            on_select: on_select_project,
                                        }
                                    }
                                }
                            }
                        } else if visible_turns.is_empty() {
                            div { class: "flex h-full items-center justify-center px-4 pb-44",
                                if selected_thread_loading {
                                    div {
                                        class: "cfu-delayed-spinner size-4 rounded-full border-2 border-muted border-t-ink animate-spin",
                                        aria_label: "Loading thread",
                                        "data-testid": "thread-loading-spinner",
                                    }
                                } else {
                                    div { class: "text-sm text-muted",
                                        {empty_thread_message(
                                        turns.is_empty(),
                                        selected_thread_id.as_deref(),
                                        thread_status.as_deref(),
                                        list_error_for_empty.as_deref(),
                                        conversations_empty,
                                        )}
                                    }
                                }
                            }
                        } else {
                            div {
                                class: "{conversation_content_class()}",
                                "data-testid": "conversation-content",
                                ThreadTurnsView {
                                    turns: turns.clone(),
                                    thread_status: thread_status.clone(),
                                    current_time_ms,
                                }
                                div {
                                    key: "native-autoscroll-{native_autoscroll_revision}",
                                    class: "h-0 overflow-hidden",
                                    aria_hidden: "true",
                                    onmounted: move |_| {
                                        crate::platform::native_conversation_content_changed(
                                            native_autoscroll_thread.clone(),
                                        );
                                    },
                                }
                            }
                        }
                    }
                    if !show_centered_composer {
                        div { class: "{composer_overlay_class()}",
                            div { class: "{composer_shell_class()}",
                                if scroll_to_bottom_button_should_render(native_scroll_button_visible()) {
                                    ScrollToBottomButton {
                                        on_scrolled: move |_| native_scroll_button_visible.set(false),
                                    }
                                }
                                if !pending_requests.is_empty() {
                                    PendingRequestsView {
                                        requests: pending_requests,
                                        on_respond: on_respond_pending_request,
                                    }
                                }
                                Composer {
                                    models,
                                    selected_model,
                                    recent_models,
                                    selected_effort,
                                    draft_key: composer_key,
                                    prompt_text: composer_prompt,
                                    context_usage: estimate_context_usage(&turns, Some(200_000)),
                                    sending,
                                    disabled: composer_disabled,
                                    status: composer_status,
                                    error: composer_error,
                                    stop_turn: stop_turn.clone(),
                                    file_drag_visible: file_drag_visible_now,
                                    on_select_model,
                                    on_select_effort,
                                    on_prompt_change: on_composer_prompt_change,
                                    on_submit_prompt,
                                    on_stop_turn,
                                    on_file_drag_visible_change: move |visible| {
                                        file_drag_visible.set(visible);
                                        if !visible {
                                            file_drag_canceled.set(false);
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
fn native_autoscroll_revision(
    thread_id: Option<&str>,
    thread_status: Option<&str>,
    turns: &[Turn],
) -> u64 {
    let mut hasher = DefaultHasher::new();
    thread_id.hash(&mut hasher);
    thread_status.hash(&mut hasher);
    serde_json::to_string(turns)
        .unwrap_or_default()
        .hash(&mut hasher);
    hasher.finish()
}

#[cfg(not(all(feature = "native", not(target_arch = "wasm32"))))]
fn native_autoscroll_revision(
    _thread_id: Option<&str>,
    _thread_status: Option<&str>,
    _turns: &[Turn],
) -> u64 {
    0
}

#[component]
fn HeaderConversationTitle(
    title: String,
    selected_thread_id: Option<String>,
    thread_status: Option<String>,
    on_archive_thread: EventHandler<String>,
    on_rename_thread: EventHandler<(String, String)>,
    on_mobile_sidebar_open: EventHandler<()>,
) -> Element {
    let archive_thread_id = selected_thread_id
        .filter(|thread_id| !thread_id.trim().is_empty() && thread_id != "new-chat");
    let header_thread_key = archive_thread_id
        .as_deref()
        .unwrap_or("new-chat")
        .to_string();

    rsx! {
        div {
            class: "{header_bar_class()}",
            "data-testid": "thread-header-bar",
            "data-thread-id": "{header_thread_key}",
            div { class: "flex min-w-0 items-center gap-2",
                button {
                    class: "flex size-7 shrink-0 items-center justify-center rounded-md text-muted hover:bg-panel hover:text-ink lg:hidden",
                    type: "button",
                    aria_label: "Open conversations",
                    "data-testid": "mobile-sidebar-toggle",
                    onclick: move |_| on_mobile_sidebar_open.call(()),
                    svg {
                        class: "size-4",
                        view_box: "0 0 24 24",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        path { d: "M4 7h16" }
                        path { d: "M4 12h16" }
                        path { d: "M4 17h16" }
                    }
                }
                HeaderThreadIcon {}
                div {
                    class: "{header_title_class()}",
                    "data-testid": "thread-header-title",
                    "{title}"
                }
                if let Some(thread_id) = archive_thread_id {
                    ConversationActionsMenu {
                        root_id: format!("header-thread-menu-{}", dom_id_suffix(&thread_id)),
                        thread_id,
                        thread_title: title.clone(),
                        trigger_class: header_actions_trigger_class().to_string(),
                        trigger_test_id: "header-thread-menu-trigger".to_string(),
                        menu_test_id: "header-thread-menu".to_string(),
                        menu_position_class: header_actions_menu_position_class().to_string(),
                        on_archive_thread,
                        on_rename_thread,
                    }
                }
            }
            if let Some(thread_status) = visible_header_thread_status(thread_status.as_deref()) {
                div { class: "hidden shrink-0 items-center gap-1 text-xs text-muted sm:flex",
                    span { class: status_dot_class(thread_status) }
                    span { "{thread_status}" }
                }
            }
        }
    }
}

#[component]
fn HeaderThreadIcon() -> Element {
    rsx! {
        svg {
            class: "size-4 shrink-0 text-muted",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.8",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            rect { x: "5", y: "4", width: "14", height: "16", rx: "2" }
            path { d: "M9 8h6" }
            path { d: "M9 12h6" }
            path { d: "M9 16h4" }
        }
    }
}

fn header_bar_class() -> &'static str {
    "flex h-10 items-center justify-between gap-3 px-5"
}

fn header_title_class() -> &'static str {
    "min-w-0 truncate text-base font-medium leading-6 text-ink"
}

fn header_actions_trigger_class() -> &'static str {
    "flex size-7 shrink-0 items-center justify-center rounded-md text-muted hover:bg-sidebar-hover hover:text-ink"
}

fn header_actions_menu_position_class() -> &'static str {
    "absolute left-0 top-8"
}

fn conversation_body_class() -> &'static str {
    "cfu-conversation-body relative min-h-0 flex-1 overflow-hidden"
}

fn conversation_scroll_class() -> &'static str {
    "absolute inset-0 overflow-y-auto bg-conversation-shell"
}

fn conversation_content_class() -> &'static str {
    "mx-auto w-full min-w-0 max-w-[49.5rem] px-4 pb-56 pt-1.5"
}

fn composer_overlay_class() -> &'static str {
    "pointer-events-none absolute inset-x-0 bottom-0 z-20 bg-transparent"
}

fn composer_shell_class() -> &'static str {
    "pointer-events-auto mx-auto max-w-[49.5rem] px-4 pb-3 pt-2"
}

#[component]
fn ScrollToBottomButton(on_scrolled: EventHandler<()>) -> Element {
    rsx! {
        button {
            id: "scroll-to-bottom",
            class: "{scroll_to_bottom_button_class()}",
            aria_label: "Scroll to bottom",
            "data-testid": "scroll-to-bottom",
            onclick: move |_| {
                crate::platform::scroll_conversation_to_bottom();
                on_scrolled.call(());
            },
            svg {
                class: "size-4",
                view_box: "0 0 20 20",
                fill: "currentColor",
                path { d: "M10 14.25a.75.75 0 0 1-.53-.22l-4-4a.75.75 0 1 1 1.06-1.06l2.72 2.72V4.5a.75.75 0 0 1 1.5 0v7.19l2.72-2.72a.75.75 0 1 1 1.06 1.06l-4 4a.75.75 0 0 1-.53.22Z" }
            }
        }
    }
}

fn scroll_to_bottom_button_should_render(native_visible: bool) -> bool {
    !cfg!(all(feature = "native", not(target_arch = "wasm32"))) || native_visible
}

fn scroll_to_bottom_button_class() -> &'static str {
    "mx-auto mb-2 flex size-8 items-center justify-center rounded-full border border-line bg-panel text-muted shadow-lg hover:text-ink"
}

#[component]
fn PendingRequestsView(
    requests: Vec<PendingAppRequest>,
    on_respond: EventHandler<PendingRequestAction>,
) -> Element {
    rsx! {
        div {
            class: "mb-1.5 space-y-1.5",
            "data-testid": "pending-requests",
            for request in requests {
                PendingRequestCard {
                    key: "{pending_request_key(&request)}",
                    request,
                    on_respond,
                }
            }
        }
    }
}

fn composer_is_disabled(error: Option<&str>, list_error: Option<&str>) -> bool {
    error.is_some() || list_error.is_some()
}

fn visible_header_thread_status(status: Option<&str>) -> Option<&str> {
    let status = status?.trim();
    if status.is_empty() || status.eq_ignore_ascii_case("idle") || is_progress_status(status) {
        None
    } else {
        Some(status)
    }
}

#[component]
fn PendingRequestCard(
    request: PendingAppRequest,
    on_respond: EventHandler<PendingRequestAction>,
) -> Element {
    let answers = use_signal(HashMap::<String, String>::new);
    let request_for_submit = request.clone();
    let submit_answers = move |_| {
        let submitted_answers = match &request_for_submit.kind {
            PendingAppRequestKind::RequestUserInput { questions, .. } => questions
                .iter()
                .filter_map(|question| {
                    answers
                        .peek()
                        .get(&question.id)
                        .map(String::to_string)
                        .filter(|answer| !answer.trim().is_empty())
                        .map(|answer| PendingUserInputAnswer {
                            question_id: question.id.clone(),
                            answers: vec![answer],
                        })
                })
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        on_respond.call(PendingRequestAction {
            request_id: request_for_submit.request_id,
            method: request_for_submit.method.clone(),
            response: PendingRequestResponse::UserInput {
                answers: submitted_answers,
            },
        });
    };

    rsx! {
        div {
            class: "rounded-md border border-warn/50 bg-panel px-3 py-2 text-sm shadow-lg",
            "data-testid": "pending-request-card",
            div { class: "flex items-start justify-between gap-3",
                div { class: "min-w-0",
                    div { class: "font-medium text-ink", "{request.title}" }
                    div { class: "mt-0.5 whitespace-pre-wrap break-words text-xs leading-5 text-muted", "{request.body}" }
                    PendingRequestDetails { request: request.clone(), answers }
                }
                PendingRequestActions {
                    request: request.clone(),
                    on_respond,
                    submit_answers,
                }
            }
        }
    }
}

#[component]
fn PendingRequestDetails(
    request: PendingAppRequest,
    answers: Signal<HashMap<String, String>>,
) -> Element {
    rsx! {
        match &request.kind {
            PendingAppRequestKind::CommandApproval { command, cwd, reason, .. } => rsx! {
                div { class: "mt-1 space-y-1 text-xs text-muted",
                    if let Some(reason) = reason {
                        div { class: "text-warn", "{reason}" }
                    }
                    if let Some(cwd) = cwd {
                        div { class: "truncate", "{cwd}" }
                    }
                    if !command.trim().is_empty() {
                        pre { class: "max-h-28 overflow-auto rounded bg-code px-2 py-1 font-mono text-[11px] leading-4 text-ink", "{command}" }
                    }
                }
            },
            PendingAppRequestKind::FileChangeApproval { reason, grant_root, .. } => rsx! {
                div { class: "mt-1 space-y-1 text-xs text-muted",
                    if let Some(reason) = reason {
                        div { class: "text-warn", "{reason}" }
                    }
                    if let Some(grant_root) = grant_root {
                        div { class: "truncate", "{grant_root}" }
                    }
                }
            },
            PendingAppRequestKind::RequestUserInput { questions, .. } => rsx! {
                div { class: "mt-2 space-y-2",
                    for question in questions {
                        div { class: "space-y-1",
                            key: "{question.id}",
                            div { class: "text-xs font-medium text-ink", "{question.header}" }
                            div { class: "text-xs text-muted", "{question.question}" }
                            if question.options.is_empty() {
                                input {
                                    class: "h-8 w-full rounded border border-line-soft bg-code px-2 text-xs text-ink outline-none focus:border-line",
                                    r#type: if question.is_secret { "password" } else { "text" },
                                    value: "{answers.read().get(&question.id).cloned().unwrap_or_default()}",
                                    oninput: {
                                        let question_id = question.id.clone();
                                        move |event| {
                                            answers.write().insert(question_id.clone(), event.value());
                                        }
                                    },
                                }
                            } else {
                                div { class: "flex flex-wrap gap-1",
                                    for option in &question.options {
                                        button {
                                            key: "{option.label}",
                                            class: "rounded border border-line-soft px-2 py-1 text-xs text-muted hover:border-line hover:text-ink",
                                            type: "button",
                                            title: "{option.description}",
                                            onclick: {
                                                let question_id = question.id.clone();
                                                let label = option.label.clone();
                                                move |_| {
                                                    answers.write().insert(question_id.clone(), label.clone());
                                                }
                                            },
                                            "{option.label}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            PendingAppRequestKind::PermissionsApproval { reason } => rsx! {
                if let Some(reason) = reason {
                    div { class: "mt-1 text-xs text-warn", "{reason}" }
                }
            },
            PendingAppRequestKind::McpElicitation { server_name, message } => rsx! {
                div { class: "mt-1 space-y-1 text-xs text-muted",
                    if let Some(server_name) = server_name {
                        div { class: "truncate", "{server_name}" }
                    }
                    if let Some(message) = message {
                        div { "{message}" }
                    }
                }
            },
            PendingAppRequestKind::Raw { method } => rsx! {
                div { class: "mt-1 text-xs text-muted", "{method}" }
            },
        }
    }
}

#[component]
fn PendingRequestActions(
    request: PendingAppRequest,
    on_respond: EventHandler<PendingRequestAction>,
    submit_answers: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        div { class: "flex shrink-0 flex-wrap justify-end gap-1",
            match &request.kind {
                PendingAppRequestKind::CommandApproval { decisions, .. }
                | PendingAppRequestKind::FileChangeApproval { decisions, .. } => rsx! {
                    for decision in decisions.iter().filter(|decision| visible_decision(decision)) {
                        button {
                            key: "{decision}",
                            class: decision_button_class(decision),
                            type: "button",
                            onclick: {
                                let request = request.clone();
                                let decision = decision.clone();
                                move |_| {
                                    on_respond.call(PendingRequestAction {
                                        request_id: request.request_id,
                                        method: request.method.clone(),
                                        response: PendingRequestResponse::ApprovalDecision {
                                            decision: decision.clone(),
                                        },
                                    });
                                }
                            },
                            "{decision_label(decision)}"
                        }
                    }
                },
                PendingAppRequestKind::RequestUserInput { .. } => rsx! {
                    button {
                        class: "rounded-md bg-ink px-2 py-1 text-xs text-page hover:bg-faint",
                        type: "button",
                        onclick: move |event| submit_answers.call(event),
                        "Submit"
                    }
                },
                _ if !pending_request_has_fallback_action(&request) => rsx! {},
                _ => rsx! {
                    span {
                        class: "rounded-md border border-line-soft px-2 py-1 text-xs text-muted hover:border-line hover:text-ink",
                        "data-testid": "pending-request-unsupported",
                        "Unsupported"
                    }
                },
            }
        }
    }
}

#[component]
fn ProjectSelector(
    choices: Vec<SelectChoice>,
    selected_cwd: Option<String>,
    selected_label: String,
    on_select: EventHandler<String>,
) -> Element {
    rsx! {
        div {
            class: "mt-2 flex items-center gap-2 px-1 text-xs text-muted",
            "data-testid": "new-chat-project-selector",
            svg {
                class: "size-3.5 shrink-0",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.8",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                rect { x: "3", y: "4", width: "18", height: "16", rx: "2" }
                path { d: "M8 4v16" }
                path { d: "M3 9h18" }
            }
            ComposerPopupSelect {
                label: "Project",
                selected_value: selected_cwd.unwrap_or_default(),
                selected_label,
                options: choices,
                recent_options: Vec::new(),
                searchable: true,
                width_style: "width: max-content; max-width: 18rem;",
                on_select,
            }
        }
    }
}

pub(crate) fn stop_turn_action(
    selected_thread_id: Option<&str>,
    turns: &[Turn],
    thread_status: Option<&str>,
) -> Option<StopTurnAction> {
    let thread_id = selected_thread_id?.trim();
    if thread_id.is_empty() {
        return None;
    }
    let turn = turns.last()?;
    let turn_id = turn.turn_id.as_deref()?.trim();
    if turn_id.is_empty() {
        return None;
    }
    if turn.status.as_deref().is_some_and(is_terminal_turn_status) {
        return None;
    }
    if turn.active_started_at_ms.is_none() && turn.work_duration_ms.is_some() {
        return None;
    }
    let active = turn.active_started_at_ms.is_some()
        || turn.status.as_deref().is_some_and(is_interruptible_status)
        || thread_status.is_some_and(is_interruptible_status);
    active.then(|| StopTurnAction {
        thread_id: thread_id.to_string(),
        turn_id: turn_id.to_string(),
    })
}

fn selected_project_label(selected_cwd: Option<&str>, choices: &[SelectChoice]) -> String {
    selected_cwd
        .and_then(|cwd| choices.iter().find(|choice| choice.value == cwd))
        .map(|choice| choice.label.clone())
        .or_else(|| choices.first().map(|choice| choice.label.clone()))
        .unwrap_or_else(|| "Project".to_string())
}

fn visible_decision(decision: &str) -> bool {
    matches!(
        decision,
        "accept" | "acceptForSession" | "decline" | "cancel"
    )
}

fn decision_label(decision: &str) -> &'static str {
    match decision {
        "accept" => "Approve",
        "acceptForSession" => "Approve session",
        "decline" => "Decline",
        "cancel" => "Cancel",
        _ => "Respond",
    }
}

fn decision_button_class(decision: &str) -> &'static str {
    match decision {
        "accept" | "acceptForSession" => "rounded-md bg-ink px-2 py-1 text-xs text-page hover:bg-faint",
        "decline" | "cancel" => "rounded-md border border-line-soft px-2 py-1 text-xs text-muted hover:border-line hover:text-ink",
        _ => "rounded-md border border-line-soft px-2 py-1 text-xs text-muted hover:border-line hover:text-ink",
    }
}

fn pending_request_has_fallback_action(request: &PendingAppRequest) -> bool {
    !matches!(
        request.kind,
        PendingAppRequestKind::CommandApproval { .. }
            | PendingAppRequestKind::FileChangeApproval { .. }
            | PendingAppRequestKind::RequestUserInput { .. }
            | PendingAppRequestKind::Raw { .. }
    )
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

fn notice_class(tone: &AppNoticeTone) -> &'static str {
    match tone {
        AppNoticeTone::Info => {
            "pointer-events-none absolute left-1/2 top-3 z-50 max-w-[min(32rem,calc(100%-2rem))] -translate-x-1/2 rounded-md border border-line bg-panel px-3 py-2 text-sm text-ink shadow-lg"
        }
        AppNoticeTone::Error => {
            "pointer-events-none absolute left-1/2 top-3 z-50 max-w-[min(32rem,calc(100%-2rem))] -translate-x-1/2 rounded-md border border-bad/60 bg-panel px-3 py-2 text-sm text-bad shadow-lg"
        }
    }
}

fn empty_thread_message(
    no_turns_loaded: bool,
    selected_thread_id: Option<&str>,
    thread_status: Option<&str>,
    list_error: Option<&str>,
    conversations_empty: bool,
) -> &'static str {
    if !no_turns_loaded {
        return "No visible messages yet.";
    }
    if list_error.is_some() {
        return "Error loading conversations.";
    }
    if selected_thread_id.is_none() {
        return if conversations_empty {
            "No conversations yet."
        } else {
            "Open a conversation."
        };
    }
    match thread_status {
        Some("idle") => "Thread has no messages yet.",
        Some("system error") => "Conversation failed to load.",
        _ => "Thread is loading.",
    }
}

fn empty_thread_is_loading(
    no_turns_loaded: bool,
    selected_thread_id: Option<&str>,
    thread_status: Option<&str>,
    list_error: Option<&str>,
    _conversations_empty: bool,
) -> bool {
    no_turns_loaded
        && selected_thread_id.is_some()
        && list_error.is_none()
        && !matches!(thread_status, Some("idle" | "system error"))
}

fn thread_header_title(title: Option<String>, selected_thread_loading: bool) -> Option<String> {
    title.or_else(|| selected_thread_loading.then(|| "Loading thread".to_string()))
}

#[cfg(test)]
#[path = "shell_test.rs"]
mod shell_test;

#[component]
fn ThreadTurnsView(
    turns: Vec<Turn>,
    thread_status: Option<String>,
    current_time_ms: i64,
) -> Element {
    let visible_turns: Vec<&Turn> = turns
        .iter()
        .filter(|turn| {
            turn.user_message.is_some() || !turn.user_inputs.is_empty() || !turn.items.is_empty()
        })
        .collect();
    let last_turn_index = visible_turns.len().saturating_sub(1);

    rsx! {
        for (turn_index, turn) in visible_turns.iter().copied().enumerate() {
            TurnView {
                key: "{turn_key(turn, turn_index)}",
                turn: turn.clone(),
                turn_index,
                is_last: turn_index == last_turn_index,
                thread_status: if turn_index == last_turn_index { thread_status.clone() } else { None },
                current_time_ms: if turn_index == last_turn_index { current_time_ms } else { 0 },
            }
        }
    }
}

/// Renders a single conversation turn: user message + all response items.
#[component]
fn TurnView(
    turn: Turn,
    turn_index: usize,
    is_last: bool,
    thread_status: Option<String>,
    current_time_ms: i64,
) -> Element {
    let has_inline_user_message = turn_has_inline_user_message(&turn);
    let has_steering_message = turn_has_steering_message(&turn);
    let turn_items = turn_display_items(&turn);
    let has_user_turn = turn.user_message.is_some()
        || !turn.user_inputs.is_empty()
        || has_inline_user_message
        || has_steering_message;
    let navigation_key = if has_user_turn {
        turn_navigation_key(&turn, turn_index)
    } else {
        String::new()
    };
    let active_elapsed_ms = if is_last {
        turn_active_elapsed_ms(turn.active_started_at_ms, current_time_ms)
    } else {
        None
    };
    let is_turn_active = active_elapsed_ms.is_some()
        || (is_last && thread_status.as_deref().is_some_and(is_progress_status));
    let (work_items, response_items) = split_turn_work_items(turn_items);
    let work_summary = turn_work_summary_label(
        !work_items.is_empty(),
        is_turn_active,
        active_elapsed_ms,
        turn.work_duration_ms,
    );
    let status_line = suppress_duplicate_work_status(
        turn_status_line(
            is_last,
            turn.status.as_deref(),
            thread_status.as_deref(),
            turn.work_duration_ms,
            active_elapsed_ms,
        ),
        work_summary.is_some(),
    );
    rsx! {
        div {
            class: "{turn_container_class()}",
            "data-role": "turn",
            "data-live-turn": if is_turn_active { "true" } else { "false" },
            "data-user-turn": "{has_user_turn}",
            "data-content-search-unit-key": "{navigation_key}",
            if (turn.user_message.is_some() || !turn.user_inputs.is_empty()) && !has_inline_user_message && !field_user_message_is_steering_followup(&turn) {
                crate::render::UserMessageView {
                    text: turn.user_message.clone().unwrap_or_default(),
                    content: turn.user_inputs.clone(),
                }
            }
            if let Some(label) = work_summary {
                details { class: "cfu-live-chunk group px-2 py-1", open: is_turn_active,
                    summary { class: crate::render::tool_class1_summary_class(),
                        span { class: "size-2 shrink-0 rounded-full bg-muted/70" }
                        span { class: "min-w-0 flex-1 truncate", "{label}" }
                        svg {
                            class: "size-4 shrink-0 transition-transform group-open:rotate-180",
                            view_box: "0 0 20 20",
                            fill: "currentColor",
                            path { d: "M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z" }
                        }
                    }
                    div { "data-testid": "turn-work-activity",
                        for (item_index, item) in work_items.into_iter().enumerate() {
                            TurnItemView {
                                key: "work-{thread_item_key(&item, item_index)}",
                                item,
                                active_elapsed_ms,
                            }
                        }
                    }
                }
            }
            for (item_index, item) in response_items.into_iter().enumerate() {
                TurnItemView {
                    key: "{thread_item_key(&item, item_index)}",
                    item,
                    active_elapsed_ms,
                }
            }
            if let Some(status_line) = status_line {
                div { "data-testid": "turn-status-line",
                    crate::render::StatusLine {
                        label: status_line,
                    }
                }
            }
        }
    }
}

fn turn_container_class() -> &'static str {
    "py-0.5"
}

fn split_turn_work_items(items: Vec<ThreadItem>) -> (Vec<ThreadItem>, Vec<ThreadItem>) {
    items.into_iter().partition(is_turn_work_item)
}

fn is_turn_work_item(item: &ThreadItem) -> bool {
    matches!(
        item,
        ThreadItem::Reasoning { .. }
            | ThreadItem::Plan { .. }
            | ThreadItem::CommandExecution { .. }
            | ThreadItem::FileChange { .. }
            | ThreadItem::McpToolCall { .. }
            | ThreadItem::DynamicToolCall { .. }
            | ThreadItem::WebSearch { .. }
            | ThreadItem::Sleep { .. }
            | ThreadItem::CollabAgentToolCall { .. }
            | ThreadItem::SubAgentActivity { .. }
    )
}

fn turn_work_summary_label(
    has_work_items: bool,
    is_active: bool,
    active_elapsed_ms: Option<i64>,
    work_duration_ms: Option<i64>,
) -> Option<String> {
    if !has_work_items {
        return None;
    }
    if is_active {
        return Some(progress_status_line("Working", active_elapsed_ms));
    }
    Some(
        work_duration_ms
            .map(|duration_ms| format!("Worked for {}", fmt_duration(duration_ms)))
            .unwrap_or_else(|| "Worked".to_string()),
    )
}

fn suppress_duplicate_work_status(
    status_line: Option<String>,
    has_work_summary: bool,
) -> Option<String> {
    if !has_work_summary {
        return status_line;
    }
    status_line.filter(|label| {
        !matches!(label.as_str(), "Working" | "Thinking" | "Worked")
            && !label.starts_with("Working for ")
            && !label.starts_with("Thinking for ")
            && !label.starts_with("Worked for ")
    })
}

fn turn_has_steering_message(turn: &Turn) -> bool {
    let mut seen_agent_message = false;
    turn.items.iter().any(|item| {
        if is_steering_followup_item(item, seen_agent_message) {
            return true;
        }
        if matches!(item, ThreadItem::AgentMessage { .. }) {
            seen_agent_message = true;
        }
        false
    })
}

fn turn_has_inline_user_message(turn: &Turn) -> bool {
    for item in &turn.items {
        if matches!(item, ThreadItem::AgentMessage { .. }) {
            return false;
        }
        if matches!(item, ThreadItem::UserMessage { .. }) {
            return true;
        }
    }
    false
}

fn turn_display_items(turn: &Turn) -> Vec<ThreadItem> {
    if field_user_message_is_steering_followup(turn) {
        return field_user_message_steering_display_items(turn);
    }

    let mut before_steer_items = Vec::with_capacity(turn.items.len());
    let mut steering_items = Vec::new();
    let mut after_steer_items = Vec::new();
    let mut seen_agent_message = false;
    let mut has_explicit_steering_message = false;
    let mut consumed_by_agent_after_steer = false;
    let mut steering_started = false;
    for item in &turn.items {
        if matches!(item, ThreadItem::SteeringUserMessage { .. }) {
            has_explicit_steering_message = true;
        }

        if !steering_started && is_steering_followup_item(item, seen_agent_message) {
            steering_started = true;
            steering_items.push(item.clone());
            continue;
        }

        if steering_started {
            if matches!(
                item,
                ThreadItem::UserMessage { .. }
                    | ThreadItem::SteeringUserMessage { .. }
                    | ThreadItem::Steered { .. }
            ) {
                steering_items.push(item.clone());
            } else {
                if matches!(item, ThreadItem::AgentMessage { .. }) {
                    consumed_by_agent_after_steer = true;
                }
                after_steer_items.push(item.clone());
            }
            continue;
        }

        if matches!(item, ThreadItem::AgentMessage { .. }) {
            seen_agent_message = true;
        }
        before_steer_items.push(item.clone());
    }
    if has_explicit_steering_message {
        remove_plain_steering_duplicates(&mut steering_items);
    }
    if consumed_by_agent_after_steer
        && !steering_items
            .iter()
            .any(|item| matches!(item, ThreadItem::Steered { .. }))
    {
        steering_items.push(ThreadItem::Steered {
            id: turn
                .turn_id
                .as_deref()
                .map(|turn_id| format!("inferred-steered:{turn_id}"))
                .unwrap_or_else(|| "inferred-steered".to_string()),
        });
    }

    before_steer_items.extend(steering_items);
    before_steer_items.extend(after_steer_items);
    before_steer_items
}

fn field_user_message_steering_display_items(turn: &Turn) -> Vec<ThreadItem> {
    let mut items = Vec::with_capacity(turn.items.len() + 1);
    let mut inserted = false;
    for item in &turn.items {
        if !inserted && matches!(item, ThreadItem::Steered { .. }) {
            items.push(field_user_message_steering_item(turn));
            inserted = true;
        }
        items.push(item.clone());
    }
    if !inserted {
        items.push(field_user_message_steering_item(turn));
    }
    items
}

fn field_user_message_is_steering_followup(turn: &Turn) -> bool {
    (turn.user_message.is_some() || !turn.user_inputs.is_empty())
        && turn
            .items
            .iter()
            .any(|item| matches!(item, ThreadItem::Steered { .. }))
        && !turn.items.iter().any(|item| {
            matches!(
                item,
                ThreadItem::UserMessage { .. } | ThreadItem::SteeringUserMessage { .. }
            )
        })
        && turn
            .items
            .iter()
            .any(|item| matches!(item, ThreadItem::AgentMessage { .. }))
}

fn field_user_message_steering_item(turn: &Turn) -> ThreadItem {
    let mut content = turn.user_inputs.clone();
    if content.is_empty() {
        if let Some(text) = turn
            .user_message
            .as_ref()
            .filter(|text| !text.trim().is_empty())
        {
            content.push(UserInput::Text {
                text: text.clone(),
                text_elements: Vec::new(),
            });
        }
    }
    ThreadItem::UserMessage {
        id: turn
            .turn_id
            .as_deref()
            .map(|turn_id| format!("field-steer:{turn_id}"))
            .unwrap_or_else(|| "field-steer".to_string()),
        client_id: None,
        content,
    }
}

fn remove_plain_steering_duplicates(items: &mut Vec<ThreadItem>) {
    let explicit_steering_texts = items
        .iter()
        .filter_map(|item| match item {
            ThreadItem::SteeringUserMessage { content, .. } => {
                let text = user_input_text(content);
                (!text.trim().is_empty()).then_some(text)
            }
            _ => None,
        })
        .collect::<Vec<_>>();

    items.retain(|item| match item {
        ThreadItem::UserMessage { content, .. } => {
            let text = user_input_text(content);
            text.trim().is_empty()
                || !explicit_steering_texts
                    .iter()
                    .any(|existing| existing == &text)
        }
        _ => true,
    });
}

fn is_steering_followup_item(item: &ThreadItem, seen_agent_message: bool) -> bool {
    matches!(
        item,
        ThreadItem::SteeringUserMessage { .. } | ThreadItem::Steered { .. }
    ) || (seen_agent_message && matches!(item, ThreadItem::UserMessage { .. }))
}

#[component]
fn TurnItemView(item: ThreadItem, active_elapsed_ms: Option<i64>) -> Element {
    crate::render::render_item_with_timing(&item, active_elapsed_ms)
}

fn turn_key(turn: &Turn, index: usize) -> String {
    turn_restore_message_id(turn)
        .or_else(|| turn.turn_id.as_deref().filter(|id| !id.trim().is_empty()))
        .map(|id| format!("turn:{id}"))
        .unwrap_or_else(|| format!("turn-index:{index}"))
}

fn turn_navigation_key(turn: &Turn, index: usize) -> String {
    turn_restore_message_id(turn)
        .or_else(|| turn.turn_id.as_deref().filter(|id| !id.trim().is_empty()))
        .map(|id| format!("user-turn:{id}"))
        .unwrap_or_else(|| format!("user-turn-index:{index}"))
}

fn turn_restore_message_id(turn: &Turn) -> Option<&str> {
    turn.items.iter().rev().find_map(|item| match item {
        ThreadItem::SteeringUserMessage {
            restore_message_id, ..
        } => Some(restore_message_id.as_str()),
        _ => None,
    })
}

fn pending_request_key(request: &PendingAppRequest) -> String {
    format!("pending:{}:{}", request.method, request.request_id)
}

pub(crate) fn thread_item_key(item: &ThreadItem, index: usize) -> String {
    let item_id = match item {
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
    };
    item_id
        .filter(|id| !id.trim().is_empty())
        .map(|id| match item {
            ThreadItem::SteeringUserMessage { .. } => format!("item:steering:{id}"),
            ThreadItem::Steered { .. } => format!("item:steered:{id}"),
            _ => format!("item:{id}"),
        })
        .unwrap_or_else(|| format!("item-index:{index}"))
}

fn turn_status_line(
    is_last: bool,
    turn_status: Option<&str>,
    thread_status: Option<&str>,
    work_duration_ms: Option<i64>,
    active_elapsed_ms: Option<i64>,
) -> Option<String> {
    if matches!(
        turn_status.map(normalized_status_key).as_deref(),
        Some("interrupted" | "aborted")
    ) {
        return Some(interrupted_status_line(work_duration_ms));
    }
    if matches!(
        turn_status.map(normalized_status_key).as_deref(),
        Some("failed" | "error")
    ) {
        return Some(progress_status_line("Failed", work_duration_ms));
    }
    if is_last {
        match thread_status.map(normalized_status_key).as_deref() {
            Some("running" | "working" | "streaming" | "in_progress" | "busy") => {
                return Some(progress_status_line(
                    "Working",
                    active_elapsed_ms.or(work_duration_ms),
                ));
            }
            Some("streaming response") => {
                return Some(progress_status_line(
                    "Working",
                    active_elapsed_ms.or(work_duration_ms),
                ))
            }
            Some("thinking") => {
                return Some(progress_status_line(
                    "Thinking",
                    active_elapsed_ms.or(work_duration_ms),
                ));
            }
            Some("waiting on approval" | "waiting_for_approval") => {
                return Some(progress_status_line(
                    "Reviewing approval request",
                    active_elapsed_ms,
                ));
            }
            Some("waiting on input" | "waiting_on_input") => {
                return Some(progress_status_line("Waiting on input", active_elapsed_ms));
            }
            Some("system error") => return Some("System error".to_string()),
            _ => {}
        }
    }
    work_duration_ms
        .filter(|duration_ms| *duration_ms > 60_000)
        .map(|duration_ms| format!("Worked for {}", fmt_duration(duration_ms)))
}

fn progress_status_line(label: &str, work_duration_ms: Option<i64>) -> String {
    match work_duration_ms {
        Some(duration_ms) => format!("{label} for {}", fmt_duration(duration_ms)),
        None => label.to_string(),
    }
}

fn interrupted_status_line(work_duration_ms: Option<i64>) -> String {
    match work_duration_ms {
        Some(duration_ms) => format!("Interrupted after {}", fmt_duration(duration_ms)),
        None => "Interrupted".to_string(),
    }
}

fn is_progress_status(status: &str) -> bool {
    matches!(
        normalized_status_key(status).as_str(),
        "running"
            | "working"
            | "streaming"
            | "streaming response"
            | "thinking"
            | "in_progress"
            | "busy"
    )
}

fn is_interruptible_status(status: &str) -> bool {
    matches!(
        normalized_status_key(status).as_str(),
        "running"
            | "working"
            | "streaming"
            | "streaming response"
            | "thinking"
            | "in_progress"
            | "busy"
            | "waiting on approval"
            | "waiting_for_approval"
            | "waiting on input"
            | "waiting_on_input"
    )
}

fn is_terminal_turn_status(status: &str) -> bool {
    matches!(
        normalized_status_key(status).as_str(),
        "completed" | "complete" | "failed" | "interrupted" | "cancelled" | "canceled"
    )
}

fn normalized_status_key(status: &str) -> String {
    status
        .trim()
        .trim_end_matches('.')
        .trim()
        .to_ascii_lowercase()
}

fn fmt_duration(ms: i64) -> String {
    crate::duration::fmt_elapsed_compact_ms(ms)
}

fn turn_active_elapsed_ms(active_started_at_ms: Option<i64>, current_time_ms: i64) -> Option<i64> {
    active_started_at_ms.map(|started_at_ms| current_time_ms.saturating_sub(started_at_ms).max(0))
}

#[cfg(target_arch = "wasm32")]
fn now_millis() -> i64 {
    Date::now() as i64
}

#[cfg(not(target_arch = "wasm32"))]
fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}
