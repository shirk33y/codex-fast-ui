use crate::components::popup::use_outside_dismiss;
use crate::platform;
use crate::types::{ConversationProject, ConversationSummary};
use dioxus::html::Key;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use gloo_timers::callback::Interval;
#[cfg(target_arch = "wasm32")]
use js_sys::Date;
use std::collections::BTreeMap;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_VISIBLE_THREADS_PER_PROJECT: usize = 5;
#[cfg(target_arch = "wasm32")]
const CONVERSATION_ACTIONS_MENU_WIDTH_PX: f64 = 128.0;
pub(crate) const CODEY_LOGO_SRC: &str = "/codey-logo.png";
pub(crate) const SIDEBAR_BACKGROUND_SRC: &str = "/sidebar-smoked-glass-bg.jpg";
#[cfg(target_arch = "wasm32")]
const RELATIVE_TIME_REFRESH_MS: u32 = 15_000;

#[component]
pub fn Sidebar(
    conversations: Vec<ConversationSummary>,
    selected_thread_id: Option<String>,
    list_error: Option<String>,
    list_loading: bool,
    search_query: String,
    new_chat_active: bool,
    on_new_chat: EventHandler<Option<String>>,
    on_select_thread: EventHandler<String>,
    on_archive_thread: EventHandler<String>,
    on_rename_thread: EventHandler<(String, String)>,
    on_move_thread: EventHandler<(String, String)>,
    on_search: EventHandler<String>,
    on_retry_list: EventHandler<()>,
    mobile_open: bool,
    on_mobile_close: EventHandler<()>,
) -> Element {
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut relative_time_now = use_signal(now_seconds);
    #[cfg(target_arch = "wasm32")]
    let _relative_time_refresh = use_hook({
        let mut relative_time_now = relative_time_now;
        move || {
            Rc::new(Interval::new(RELATIVE_TIME_REFRESH_MS, move || {
                tracing::trace!("refresh sidebar relative times");
                relative_time_now.set(now_seconds());
            }))
        }
    });
    #[cfg(target_arch = "wasm32")]
    use_drop(move || {
        drop(_relative_time_refresh);
    });
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let now = now_seconds();
        if relative_time_now.peek().abs_diff(now) >= 1 {
            relative_time_now.set(now_seconds());
        }
    });
    let current_time = relative_time_now();
    let projects = group_projects(&conversations);
    let is_searching = !search_query.trim().is_empty();
    let mut collapsed_projects = use_signal(BTreeMap::<String, bool>::new);
    let mut project_pages = use_signal(BTreeMap::<String, usize>::new);
    let mut dragged_thread_id = use_signal(|| None::<String>);
    let mut drag_target_project = use_signal(|| None::<String>);
    let mut drag_target_thread = use_signal(|| None::<String>);
    let collapsed_snapshot = collapsed_projects.read().clone();
    let page_snapshot = project_pages.read().clone();
    let project_rows: Vec<(ConversationProject, bool, usize)> = projects
        .into_iter()
        .map(|project| {
            let collapsed = collapsed_snapshot
                .get(&project.cwd)
                .copied()
                .unwrap_or(false);
            let page = page_snapshot.get(&project.cwd).copied().unwrap_or(0);
            (project, collapsed, page)
        })
        .collect();

    rsx! {
        aside {
            class: "{sidebar_class(mobile_open)}",
            role: "navigation",
            aria_label: "Conversations",
            "data-testid": "sidebar",
            div {
                class: "{sidebar_background_class()}",
                aria_hidden: "true",
                img {
                    class: "{sidebar_background_image_class()}",
                    src: SIDEBAR_BACKGROUND_SRC,
                    alt: "",
                }
                div { class: "absolute inset-0 bg-sidebar/78" }
                div { class: "absolute inset-0 bg-panel/10 backdrop-blur-sm" }
            }
            div { class: "relative z-10 px-2.5 pt-3 pb-6",
                div { class: "mb-3 flex items-center px-2 py-2",
                    button {
                        class: "h-auto max-h-12 w-full max-w-[170px] cursor-pointer",
                        type: "button",
                        aria_label: "Reload application",
                        "data-testid": "sidebar-logo-reload",
                        onclick: move |_| platform::confirm_and_reload("Reload Codex Fast UI?"),
                        img {
                            class: "h-auto w-full object-contain",
                            src: CODEY_LOGO_SRC,
                            alt: "Codey",
                            "data-testid": "sidebar-logo",
                        }
                    }
                }
                button {
                    class: if new_chat_active {
                        "flex h-8 w-full items-center gap-2 rounded-lg bg-sidebar-active px-2 text-left text-sm text-sidebar-ink"
                    } else {
                        "flex h-8 w-full items-center gap-2 rounded-lg px-2 text-left text-sm text-sidebar-ink hover:bg-sidebar-hover"
                    },
                    type: "button",
                    aria_label: "New chat",
                    "data-testid": "new-chat-button",
                    onclick: move |_| {
                        on_new_chat.call(None);
                        on_mobile_close.call(());
                    },
                    SidebarIcon { kind: SidebarIconKind::NewChat }
                    span { "New chat" }
                }
            }

            div {
                class: "relative z-10 mx-2.5 mb-3 flex h-9 min-h-9 shrink-0 items-center gap-2 rounded-lg border border-sidebar-line bg-sidebar-active px-2 text-sidebar-muted",
                style: "height: 2.25rem; min-height: 2.25rem;",
                SidebarIcon { kind: SidebarIconKind::Search }
                input {
                    class: "h-8 min-h-8 min-w-0 flex-1 bg-transparent text-sm leading-5 text-sidebar-ink outline-none placeholder:text-muted",
                    r#type: "text",
                    value: "{search_query}",
                    placeholder: "Search chats",
                    aria_label: "Search chats",
                    "data-testid": "sidebar-search-input",
                    oninput: move |event| on_search.call(event.value()),
                }
                button {
                    class: if search_query.trim().is_empty() {
                        "flex size-6 shrink-0 pointer-events-none items-center justify-center rounded-md text-sidebar-ink opacity-0"
                    } else {
                        "flex size-6 shrink-0 items-center justify-center rounded-md text-sidebar-ink opacity-80 hover:bg-sidebar-hover hover:opacity-100"
                    },
                    type: "button",
                    aria_label: "Clear search",
                    disabled: search_query.trim().is_empty(),
                    "data-testid": "sidebar-search-clear",
                    onclick: move |_| on_search.call(String::new()),
                    svg {
                        class: "size-4",
                        view_box: "0 0 24 24",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M18 6 6 18" }
                        path { d: "M6 6l12 12" }
                    }
                }
            }

            nav { class: "relative z-10 px-2.5 pb-4",
                if project_rows.is_empty() {
                    SidebarEmptyState {
                        is_searching,
                        list_error: list_error.clone(),
                        list_loading,
                        on_retry: on_retry_list,
                    }
                } else if let Some(_err) = list_error {
                    div { class: "mb-2 flex items-center gap-1 px-2 text-xs text-sidebar-muted",
                        span { "Error loading chats" }
                        button {
                            class: "text-sidebar-ink hover:text-ink",
                            type: "button",
                            "data-testid": "sidebar-retry-list",
                            onclick: move |_| on_retry_list.call(()),
                            "Retry"
                        }
                    }
                }
                for (project, collapsed, visible_page) in project_rows {
                    ProjectGroup {
                        key: "{project.cwd}",
                        project,
                        selected_thread_id: selected_thread_id.clone(),
                        collapsed,
                        visible_page,
                        current_time,
                        on_toggle_project: move |cwd: String| {
                            let mut state = collapsed_projects.write();
                            let entry = state.entry(cwd).or_insert(false);
                            *entry = !*entry;
                        },
                        on_show_more: move |cwd: String| {
                            let mut state = project_pages.write();
                            let entry = state.entry(cwd).or_insert(0);
                            *entry = entry.saturating_add(1);
                        },
                        on_show_less: move |cwd: String| {
                            let mut state = project_pages.write();
                            let entry = state.entry(cwd).or_insert(0);
                            *entry = entry.saturating_sub(1);
                        },
                        on_select_thread,
                        on_new_chat,
                        on_archive_thread,
                        on_rename_thread,
                        on_move_thread: move |(thread_id, project_cwd): (String, String)| {
                            on_move_thread.call((thread_id, project_cwd));
                            dragged_thread_id.set(None);
                            drag_target_project.set(None);
                            drag_target_thread.set(None);
                        },
                        dragged_thread_id: dragged_thread_id(),
                        drag_target_project: drag_target_project(),
                        drag_target_thread: drag_target_thread(),
                        on_drag_start: move |thread_id: String| {
                            dragged_thread_id.set(Some(thread_id));
                            drag_target_project.set(None);
                            drag_target_thread.set(None);
                        },
                        on_drag_end: move |_| {
                            dragged_thread_id.set(None);
                            drag_target_project.set(None);
                            drag_target_thread.set(None);
                        },
                        on_drag_over_project: move |project_cwd: String| {
                            drag_target_project.set(Some(project_cwd));
                            drag_target_thread.set(None);
                        },
                        on_drag_over_thread: move |thread_id: String| {
                            drag_target_thread.set(Some(thread_id));
                            drag_target_project.set(None);
                        },
                        on_mobile_close,
                    }
                }
            }
        }
    }
}

pub(crate) fn sidebar_class(mobile_open: bool) -> &'static str {
    if mobile_open {
        "cfu-sidebar-scroll fixed inset-y-0 left-0 z-40 flex h-screen w-[294px] shrink-0 flex-col overflow-y-auto border-r border-sidebar-line bg-sidebar text-sidebar-ink lg:relative lg:z-auto"
    } else {
        "cfu-sidebar-scroll relative hidden h-screen w-[294px] shrink-0 flex-col overflow-y-auto border-r border-sidebar-line bg-sidebar text-sidebar-ink lg:flex"
    }
}

pub(crate) fn sidebar_background_class() -> &'static str {
    "pointer-events-none absolute inset-0 z-0 isolate overflow-hidden"
}

pub(crate) fn sidebar_background_image_class() -> &'static str {
    "absolute -inset-8 h-[calc(100%+4rem)] w-[calc(100%+4rem)] max-w-none scale-110 object-cover object-center opacity-35 blur-xl saturate-125"
}

#[component]
fn SidebarEmptyState(
    is_searching: bool,
    list_error: Option<String>,
    list_loading: bool,
    on_retry: EventHandler<()>,
) -> Element {
    rsx! {
        div {
            class: "flex min-h-10 items-center justify-center px-2 py-3 text-xs text-sidebar-muted",
            "data-loading": "{list_loading}",
            if let Some(_err) = list_error {
                div { class: "flex items-center gap-1",
                    span { "Error loading chats" }
                    button {
                        class: "text-sidebar-ink hover:text-ink",
                        type: "button",
                        "data-testid": "sidebar-retry-list",
                        onclick: move |_| on_retry.call(()),
                        "Retry"
                    }
                }
            } else if is_searching {
                span { class: "w-full text-left", "No matching conversations." }
            } else {
                span {
                    class: "cfu-delayed-spinner inline-block size-3 rounded-full border-2 border-sidebar-muted border-t-sidebar-ink animate-spin",
                    aria_label: "Loading chats",
                    "data-testid": "sidebar-loading-spinner",
                }
            }
        }
    }
}

#[component]
fn ProjectGroup(
    project: ConversationProject,
    selected_thread_id: Option<String>,
    collapsed: bool,
    visible_page: usize,
    current_time: i64,
    on_toggle_project: EventHandler<String>,
    on_show_more: EventHandler<String>,
    on_show_less: EventHandler<String>,
    on_select_thread: EventHandler<String>,
    on_new_chat: EventHandler<Option<String>>,
    on_archive_thread: EventHandler<String>,
    on_rename_thread: EventHandler<(String, String)>,
    on_move_thread: EventHandler<(String, String)>,
    dragged_thread_id: Option<String>,
    drag_target_project: Option<String>,
    drag_target_thread: Option<String>,
    on_drag_start: EventHandler<String>,
    on_drag_end: EventHandler<()>,
    on_drag_over_project: EventHandler<String>,
    on_drag_over_thread: EventHandler<String>,
    on_mobile_close: EventHandler<()>,
) -> Element {
    let thread_window = sidebar_thread_window(
        &project.threads,
        visible_page,
        selected_thread_id.as_deref(),
    );
    let hidden_count = thread_window.hidden_count;
    let visible_threads = thread_window.visible;
    let has_more = hidden_count > 0;
    let has_less = visible_page > 0 && project.threads.len() > MAX_VISIBLE_THREADS_PER_PROJECT;
    let project_cwd_for_toggle = project.cwd.clone();
    let project_cwd_for_new_chat = project.cwd.clone();
    let project_cwd_for_new_chat_key = project.cwd.clone();
    let project_cwd_for_more = project.cwd.clone();
    let project_cwd_for_less = project.cwd.clone();
    let project_cwd_attr = project.cwd.clone();
    let project_cwd_attr_less = project.cwd.clone();
    let project_cwd_for_drag = project.cwd.clone();
    let project_cwd_for_drop = project.cwd.clone();
    let dragged_thread_id_for_project_over = dragged_thread_id.clone();
    let dragged_thread_id_for_project_drop = dragged_thread_id.clone();
    let is_project_drop_target =
        dragged_thread_id.is_some() && drag_target_project.as_deref() == Some(project.cwd.as_str());

    rsx! {
        section {
            class: "{project_group_class(is_project_drop_target)}",
            "data-project-cwd": "{project.cwd}",
            ondragover: move |event| {
                if dragged_thread_id_for_project_over.is_none() {
                    return;
                }
                event.prevent_default();
                on_drag_over_project.call(project_cwd_for_drag.clone());
            },
            ondrop: move |event| {
                event.prevent_default();
                if let Some(thread_id) = dragged_thread_id_for_project_drop.clone() {
                    on_move_thread.call((thread_id, project_cwd_for_drop.clone()));
                }
            },
            div { class: "group/project mb-1 flex h-7 w-full items-center gap-1 text-sm text-sidebar-ink",
                button {
                    class: "flex h-7 min-w-0 flex-1 items-center gap-2 rounded-lg px-2 text-left hover:text-ink",
                    type: "button",
                    aria_label: "Toggle project",
                    onclick: move |_| on_toggle_project.call(project_cwd_for_toggle.clone()),
                    SidebarIcon { kind: SidebarIconKind::Project }
                    div { class: "min-w-0 flex-1",
                        div { class: "truncate", "{project.label}" }
                    }
                }
                button {
                    class: "hidden size-6 shrink-0 items-center justify-center rounded-md text-sidebar-muted hover:bg-sidebar-hover hover:text-sidebar-ink group-hover/project:flex group-focus-within/project:flex",
                    type: "button",
                    aria_label: "New chat in project",
                    "data-testid": "sidebar-project-new-chat",
                    onclick: move |event| {
                        event.stop_propagation();
                        on_new_chat.call(Some(project_cwd_for_new_chat.clone()));
                        on_mobile_close.call(());
                    },
                    onkeydown: move |event| {
                        if event.key() == Key::Enter || event.key() == Key::Character(" ".to_string()) {
                            event.prevent_default();
                            event.stop_propagation();
                            on_new_chat.call(Some(project_cwd_for_new_chat_key.clone()));
                            on_mobile_close.call(());
                        }
                    },
                    SidebarIcon { kind: SidebarIconKind::NewChat }
                }
            }
            if !collapsed {
                div { class: "space-y-0.5",
                    for thread in visible_threads {
                        ThreadRow {
                            key: "{thread.id}",
                            selected: selected_thread_id.as_ref() == Some(&thread.id),
                            is_drop_target: drag_target_thread.as_deref() == Some(thread.id.as_str()),
                            thread: thread.clone(),
                            current_time,
                            on_select_thread,
                            on_archive_thread,
                            on_rename_thread,
                            on_move_thread,
                            dragged_thread_id: dragged_thread_id.clone(),
                            on_drag_start,
                            on_drag_end,
                            on_drag_over_thread,
                            on_mobile_close,
                        }
                    }
                }
                if has_more || has_less {
                    div { class: "mt-1 flex h-7 items-center gap-3 px-8 text-xs",
                        if has_more {
                            button {
                                class: "text-left text-sidebar-muted hover:text-sidebar-ink",
                                type: "button",
                                aria_label: "Show more conversations",
                                "data-testid": "sidebar-show-more",
                                "data-project-cwd": "{project_cwd_attr}",
                                onclick: move |_| on_show_more.call(project_cwd_for_more.clone()),
                                "{show_more_label(hidden_count)}"
                            }
                        }
                        if has_less {
                            button {
                                class: "text-left text-sidebar-muted hover:text-sidebar-ink",
                                type: "button",
                                aria_label: "Show fewer conversations",
                                "data-testid": "sidebar-show-less",
                                "data-project-cwd": "{project_cwd_attr_less}",
                                onclick: move |_| on_show_less.call(project_cwd_for_less.clone()),
                                "Show less"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ThreadRow(
    thread: ConversationSummary,
    selected: bool,
    current_time: i64,
    on_select_thread: EventHandler<String>,
    on_archive_thread: EventHandler<String>,
    on_rename_thread: EventHandler<(String, String)>,
    on_move_thread: EventHandler<(String, String)>,
    dragged_thread_id: Option<String>,
    is_drop_target: bool,
    on_drag_start: EventHandler<String>,
    on_drag_end: EventHandler<()>,
    on_drag_over_thread: EventHandler<String>,
    on_mobile_close: EventHandler<()>,
) -> Element {
    let row_class = if selected {
        "group relative h-8 rounded-lg bg-sidebar-active text-sm text-sidebar-ink [container-type:inline-size]"
    } else {
        "group relative h-8 rounded-lg text-sm text-sidebar-ink hover:bg-sidebar-hover [container-type:inline-size]"
    };

    let age = relative_time_at(thread.updated_at, current_time);
    let active = selected && matches!(thread.status.as_str(), "active" | "running" | "in_progress");
    let thread_id_for_select = thread.id.clone();
    let thread_id_for_drag = thread.id.clone();
    let thread_id_for_drag_over = thread.id.clone();
    let thread_id_for_drop_over = thread.id.clone();
    let thread_id_for_drop = thread.id.clone();
    let project_cwd_for_drop = thread.cwd.clone();
    let dragged_thread_id_for_over = dragged_thread_id.clone();
    let dragged_thread_id_for_drop = dragged_thread_id.clone();
    let root_id = format!("sidebar-thread-menu-{}", dom_id_suffix(&thread.id));

    rsx! {
        div {
            class: "{thread_row_class(row_class, is_drop_target)}",
            draggable: true,
            ondragstart: move |_| on_drag_start.call(thread_id_for_drag.clone()),
            ondragend: move |_| on_drag_end.call(()),
            ondragover: move |event| {
                if dragged_thread_id_for_over.is_none()
                    || dragged_thread_id_for_over.as_deref()
                        == Some(thread_id_for_drag_over.as_str())
                {
                    return;
                }
                event.prevent_default();
                event.stop_propagation();
                on_drag_over_thread.call(thread_id_for_drop_over.clone());
            },
            ondrop: move |event| {
                event.prevent_default();
                event.stop_propagation();
                if let Some(thread_id) = dragged_thread_id_for_drop.clone() {
                    if thread_id != thread_id_for_drop {
                        on_move_thread.call((thread_id, project_cwd_for_drop.clone()));
                    }
                }
            },
            "data-testid": "sidebar-thread-row",
            "data-thread-id": "{thread.id}",
            button {
                class: "{thread_select_class()}",
                type: "button",
                "data-testid": "sidebar-thread-select",
                onclick: move |_| {
                    on_select_thread.call(thread_id_for_select.clone());
                    on_mobile_close.call(());
                },
                div { class: "min-w-0 flex-1 truncate pr-1", "{thread.title}" }
                if active {
                    span { class: "cfu-delayed-spinner size-3 shrink-0 rounded-full border-2 border-sidebar-muted border-t-sidebar-ink animate-spin" }
                } else if !age.is_empty() {
                    div {
                        class: "w-8 shrink-0 overflow-hidden text-right text-xs tabular-nums text-sidebar-muted group-hover:hidden group-focus-within:hidden @max-[11rem]:hidden",
                        "data-testid": "sidebar-thread-relative-time",
                        "{age}"
                    }
                }
            }
            div {
                class: "pointer-events-none absolute right-1 top-1 flex shrink-0 opacity-0 group-hover:pointer-events-auto group-hover:opacity-100 group-focus-within:pointer-events-auto group-focus-within:opacity-100 max-lg:pointer-events-auto max-lg:opacity-100",
                ConversationActionsMenu {
                    root_id,
                    thread_id: thread.id.clone(),
                    thread_title: thread.title.clone(),
                    trigger_class: "flex size-6 items-center justify-center rounded-md text-sidebar-muted hover:bg-sidebar-hover hover:text-sidebar-ink".to_string(),
                    trigger_test_id: "sidebar-thread-menu-trigger".to_string(),
                    menu_test_id: "sidebar-thread-menu".to_string(),
                    menu_position_class: "fixed".to_string(),
                    menu_fixed_to_right: true,
                    on_archive_thread,
                    on_rename_thread,
                }
            }
        }
    }
}

pub(crate) fn project_group_class(is_drop_target: bool) -> &'static str {
    if is_drop_target {
        "mb-5 rounded-lg outline outline-2 outline-accent/80 outline-offset-2"
    } else {
        "mb-5"
    }
}

pub(crate) fn thread_row_class(row_class: &'static str, is_drop_target: bool) -> String {
    if is_drop_target {
        format!("{row_class} before:absolute before:inset-x-0 before:-top-1 before:h-0.5 before:bg-accent")
    } else {
        row_class.to_string()
    }
}

pub(crate) fn conversation_actions_menu_class(open: bool, position_class: &str) -> String {
    let display = if open { "block" } else { "hidden" };
    format!(
        "{position_class} isolate z-50 {display} w-32 rounded-lg border border-sidebar-line bg-[#171717] p-1 text-xs shadow-2xl shadow-black/40"
    )
}

pub(crate) fn conversation_actions_menu_root_class() -> &'static str {
    "relative shrink-0"
}

#[cfg(target_arch = "wasm32")]
fn conversation_actions_menu_style(root_id: &str, fixed_to_right: bool) -> String {
    if !fixed_to_right {
        return String::new();
    }
    let Some(window) = web_sys::window() else {
        return String::new();
    };
    let Some(document) = window.document() else {
        return String::new();
    };
    let Some(root) = document.get_element_by_id(root_id) else {
        return String::new();
    };
    let (rect_left, rect_right, rect_top) = root
        .query_selector("[data-testid=\"sidebar-thread-menu-trigger\"]")
        .ok()
        .flatten()
        .map(|trigger| {
            let rect = trigger.get_bounding_client_rect();
            (rect.left(), rect.right(), rect.top())
        })
        .filter(|(left, right, _)| right > left)
        .unwrap_or_else(|| {
            let rect = root.get_bounding_client_rect();
            (rect.left(), rect.right(), rect.top())
        });
    let viewport_width = window
        .inner_width()
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);
    let gap = 4.0;
    let viewport_margin = 8.0;
    let preferred_left = rect_right + gap;
    let max_left = viewport_width - CONVERSATION_ACTIONS_MENU_WIDTH_PX - viewport_margin;
    let left = if viewport_width > 0.0 && preferred_left > max_left {
        (rect_left - CONVERSATION_ACTIONS_MENU_WIDTH_PX - gap).max(viewport_margin)
    } else {
        preferred_left
    };
    let top = rect_top.max(viewport_margin);
    format!("left: {left:.1}px; top: {top:.1}px;")
}

#[cfg(not(target_arch = "wasm32"))]
fn conversation_actions_menu_style(_root_id: &str, fixed_to_right: bool) -> String {
    if fixed_to_right {
        "left: 0px; top: 0px;".to_string()
    } else {
        String::new()
    }
}

#[component]
pub(crate) fn ConversationActionsMenu(
    root_id: String,
    thread_id: String,
    thread_title: String,
    trigger_class: String,
    trigger_test_id: String,
    menu_test_id: String,
    menu_position_class: String,
    #[props(default = false)] menu_fixed_to_right: bool,
    on_archive_thread: EventHandler<String>,
    on_rename_thread: EventHandler<(String, String)>,
) -> Element {
    let mut menu_open = use_signal(|| false);
    let mut menu_style = use_signal(String::new);
    let mut rename_open = use_signal(|| false);
    let mut rename_value = use_signal(|| thread_title.clone());
    let menu_is_open = menu_open();
    let menu_style_value = menu_style.read().clone();
    let thread_id_for_archive = thread_id.clone();
    let thread_id_for_rename = thread_id.clone();
    let thread_title_for_rename = thread_title.clone();
    let root_id_for_click = root_id.clone();
    let root_id_for_key = root_id.clone();
    let root_id_for_position_effect = root_id.clone();
    use_outside_dismiss(root_id.clone(), menu_open, move || {
        menu_open.set(false);
        rename_open.set(false);
    });
    use_effect(move || {
        if !menu_open() || !menu_fixed_to_right {
            return;
        }
        let next_style = conversation_actions_menu_style(&root_id_for_position_effect, true);
        if menu_style.peek().as_str() != next_style.as_str() {
            menu_style.set(next_style);
        }
    });

    rsx! {
        div {
            id: "{root_id}",
            class: "{conversation_actions_menu_root_class()}",
            button {
                class: "{trigger_class}",
                type: "button",
                aria_label: "Conversation actions",
                aria_expanded: menu_is_open,
                aria_haspopup: "menu",
                "data-testid": "{trigger_test_id}",
                onclick: move |event| {
                    event.stop_propagation();
                    if menu_open() {
                        menu_open.set(false);
                        rename_open.set(false);
                    } else {
                        menu_style.set(conversation_actions_menu_style(
                            &root_id_for_click,
                            menu_fixed_to_right,
                        ));
                        menu_open.set(true);
                    }
                },
                onkeydown: move |event| {
                    if event.key() == Key::Escape {
                        event.stop_propagation();
                        menu_open.set(false);
                        rename_open.set(false);
                    } else if event.key() == Key::Enter || event.key() == Key::Character(" ".to_string()) {
                        event.prevent_default();
                        event.stop_propagation();
                        if menu_open() {
                            menu_open.set(false);
                        } else {
                            menu_style.set(conversation_actions_menu_style(
                                &root_id_for_key,
                                menu_fixed_to_right,
                            ));
                            menu_open.set(true);
                        }
                    }
                },
                svg {
                    class: "size-4",
                    view_box: "0 0 24 24",
                    fill: "currentColor",
                    circle { cx: "5", cy: "12", r: "1.7" }
                    circle { cx: "12", cy: "12", r: "1.7" }
                    circle { cx: "19", cy: "12", r: "1.7" }
                }
            }
            div {
                    class: "{conversation_actions_menu_class(menu_is_open, menu_position_class.as_str())}",
                    style: "background-color: #171717; opacity: 1; {menu_style_value}",
                    role: "menu",
                    "data-testid": "{menu_test_id}",
                if rename_open() {
                    div { class: "space-y-1 p-1",
                        input {
                            class: "h-7 w-full rounded-md border border-sidebar-line bg-panel px-2 text-xs text-sidebar-ink outline-none focus:border-muted",
                            r#type: "text",
                            value: "{rename_value}",
                            aria_label: "Conversation name",
                            "data-testid": "conversation-rename-input",
                            oninput: move |event| rename_value.set(event.value()),
                            onkeydown: move |event| {
                                if event.key() == Key::Escape {
                                    event.stop_propagation();
                                    rename_open.set(false);
                                    menu_open.set(false);
                                }
                            },
                        }
                        div { class: "flex justify-end gap-1",
                            button {
                                class: "h-6 rounded px-2 text-xs text-muted hover:bg-[#242424] hover:text-sidebar-ink",
                                type: "button",
                                onclick: move |_| {
                                    rename_open.set(false);
                                    menu_open.set(false);
                                },
                                "Cancel"
                            }
                            button {
                                class: "h-6 rounded bg-sidebar-active px-2 text-xs text-sidebar-ink hover:bg-sidebar-hover",
                                type: "button",
                                "data-testid": "conversation-rename-save",
                                onclick: move |event| {
                                    event.stop_propagation();
                                    let name = rename_value().trim().to_string();
                                    if name.is_empty() {
                                        return;
                                    }
                                    rename_open.set(false);
                                    menu_open.set(false);
                                    on_rename_thread.call((thread_id_for_rename.clone(), name));
                                },
                                "Save"
                            }
                        }
                    }
                } else {
                    button {
                        class: "flex h-7 w-full items-center rounded-md px-2 text-left text-xs text-sidebar-ink hover:bg-[#242424]",
                        type: "button",
                        role: "menuitem",
                        "data-testid": "conversation-rename",
                        onclick: move |event| {
                            event.stop_propagation();
                            rename_value.set(thread_title_for_rename.clone());
                            rename_open.set(true);
                        },
                        "Rename chat"
                    }
                    button {
                        class: "flex h-7 w-full items-center rounded-md px-2 text-left text-xs text-sidebar-ink hover:bg-[#242424]",
                        type: "button",
                        role: "menuitem",
                        "data-testid": "conversation-archive",
                        onclick: move |event| {
                            event.stop_propagation();
                            menu_open.set(false);
                            on_archive_thread.call(thread_id_for_archive.clone());
                        },
                        onkeydown: move |event| {
                            if event.key() == Key::Escape {
                                event.stop_propagation();
                                menu_open.set(false);
                            }
                        },
                        "Archive chat"
                    }
                }
            }
        }
    }
}

pub(crate) fn dom_id_suffix(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_') {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

fn show_more_label(hidden_count: usize) -> String {
    format!("Show more ({hidden_count})")
}

fn thread_select_class() -> &'static str {
    "flex h-8 w-full items-center gap-2 rounded-lg pl-8 pr-2 text-left group-hover:pr-8 group-focus-within:pr-8"
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SidebarIconKind {
    NewChat,
    Project,
    Search,
}

#[component]
fn SidebarIcon(kind: SidebarIconKind) -> Element {
    match kind {
        SidebarIconKind::NewChat => rsx! {
            svg {
                class: "size-4 shrink-0 text-sidebar-icon",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.8",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                path { d: "M12 20h9" }
                path { d: "M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z" }
            }
        },
        SidebarIconKind::Project => rsx! {
            svg {
                class: "size-4 shrink-0 text-sidebar-icon",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.8",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                path { d: "M6 3h7l5 5v13H6a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z" }
                path { d: "M13 3v6h6" }
                path { d: "M8 13h8" }
                path { d: "M8 17h6" }
            }
        },
        SidebarIconKind::Search => rsx! {
            svg {
                class: "size-4 shrink-0 text-sidebar-icon",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.8",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                circle { cx: "11", cy: "11", r: "7" }
                path { d: "m20 20-3.5-3.5" }
            }
        },
    }
}

fn group_projects(conversations: &[ConversationSummary]) -> Vec<ConversationProject> {
    let mut groups: BTreeMap<String, Vec<ConversationSummary>> = BTreeMap::new();
    for thread in conversations {
        groups
            .entry(thread.cwd.clone())
            .or_default()
            .push(thread.clone());
    }
    let mut projects: Vec<ConversationProject> = groups
        .into_iter()
        .map(|(cwd, mut threads)| {
            threads.sort_by_key(|thread| std::cmp::Reverse(thread.updated_at));
            ConversationProject {
                label: project_label(&cwd),
                cwd,
                threads,
            }
        })
        .collect();
    projects.sort_by_key(|project| {
        std::cmp::Reverse(
            project
                .threads
                .first()
                .map(|thread| thread.updated_at)
                .unwrap_or_default(),
        )
    });
    projects
}

#[derive(Clone, Debug, PartialEq)]
struct SidebarThreadWindow {
    visible: Vec<ConversationSummary>,
    hidden_count: usize,
}

fn sidebar_thread_window(
    threads: &[ConversationSummary],
    visible_page: usize,
    selected_thread_id: Option<&str>,
) -> SidebarThreadWindow {
    let selected_page = selected_thread_id
        .and_then(|selected| threads.iter().position(|thread| thread.id == selected))
        .map(|index| index / MAX_VISIBLE_THREADS_PER_PROJECT)
        .unwrap_or(0);
    let effective_page = visible_page.max(selected_page);
    let visible_count = MAX_VISIBLE_THREADS_PER_PROJECT
        .saturating_mul(effective_page.saturating_add(1))
        .min(threads.len());
    SidebarThreadWindow {
        visible: threads.iter().take(visible_count).cloned().collect(),
        hidden_count: threads.len().saturating_sub(visible_count),
    }
}

pub(crate) fn project_label(cwd: &str) -> String {
    cwd.rsplit('/')
        .find(|part| !part.is_empty())
        .unwrap_or("No project")
        .to_string()
}

#[cfg(test)]
#[path = "sidebar_test.rs"]
mod sidebar_test;

fn relative_time_at(timestamp: i64, now: i64) -> String {
    if timestamp <= 0 {
        return String::new();
    }
    let delta = now.saturating_sub(timestamp);
    match delta {
        0..=59 => "now".to_string(),
        60..=3599 => format!("{}m", delta / 60),
        3600..=86_399 => format!("{}h", delta / 3600),
        86_400..=604_799 => format!("{}d", delta / 86_400),
        _ => format!("{}w", delta / 604_800),
    }
}

#[cfg(target_arch = "wasm32")]
fn now_seconds() -> i64 {
    (Date::now() / 1000.0) as i64
}

#[cfg(not(target_arch = "wasm32"))]
fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}
