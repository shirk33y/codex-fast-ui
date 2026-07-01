use crate::types::{ConversationProject, ConversationSummary};
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use js_sys::Date;
use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

#[component]
pub fn Sidebar(
    conversations: Vec<ConversationSummary>,
    selected_thread_id: Option<String>,
    list_error: Option<String>,
    on_select_thread: EventHandler<String>,
) -> Element {
    let projects = group_projects(&conversations);
    let mut collapsed_projects = use_signal(BTreeMap::<String, bool>::new);
    let collapsed_snapshot = collapsed_projects.read().clone();
    let project_rows: Vec<(ConversationProject, bool)> = projects
        .into_iter()
        .map(|project| {
            let collapsed = collapsed_snapshot
                .get(&project.cwd)
                .copied()
                .unwrap_or(false);
            (project, collapsed)
        })
        .collect();

    rsx! {
        aside { class: "hidden lg:flex lg:flex-col w-[300px] border-r border-line-soft bg-code h-screen sticky top-0 overflow-y-auto",
            div { class: "px-4 py-3",
                div { class: "text-base font-semibold text-ink", "Codex Fast UI" }
                div { class: "mt-1 text-sm text-muted", "Conversations" }
            }

            if let Some(err) = list_error {
                div { class: "mx-4 mb-3 rounded border border-line-soft bg-panel px-3 py-2 text-xs text-muted",
                    "App-server unavailable. Showing fixture fallback."
                    div { class: "mt-1 line-clamp-3 text-faint", "{err}" }
                }
            }

            nav { class: "px-2 pb-4",
                if project_rows.is_empty() {
                    div { class: "px-2 py-3 text-xs text-muted",
                        "No app-server conversations loaded."
                    }
                }
                for (project, collapsed) in project_rows {
                    ProjectGroup {
                        project,
                        selected_thread_id: selected_thread_id.clone(),
                        collapsed,
                        on_toggle_project: move |cwd: String| {
                            let mut state = collapsed_projects.write();
                            let entry = state.entry(cwd).or_insert(false);
                            *entry = !*entry;
                        },
                        on_select_thread,
                    }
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
    on_toggle_project: EventHandler<String>,
    on_select_thread: EventHandler<String>,
) -> Element {
    rsx! {
            section { class: "mb-2",
                button {
                class: "flex w-full items-center gap-2 px-2 pb-1 text-left",
                onclick: move |_| on_toggle_project.call(project.cwd.clone()),
                svg {
                    class: "size-3 shrink-0 text-faint transition-transform",
                    style: if collapsed { "transform: rotate(-90deg);" } else { "" },
                    view_box: "0 0 20 20",
                    fill: "currentColor",
                    path { d: "M7.529 3.779a.625.625 0 01.942 0l5.75 5.75a.625.625 0 010 .942l-5.75 5.75a.625.625 0 01-.942-.942L12.808 10 7.529 4.72a.625.625 0 010-.942z" }
                }
                div { class: "min-w-0 flex-1",
                    div { class: "truncate text-[11px] font-medium uppercase tracking-wide text-muted", "{project.label}" }
                }
            }
            if !collapsed {
                div { class: "space-y-0.5",
                    for thread in project.threads {
                        ThreadRow {
                            selected: selected_thread_id.as_ref() == Some(&thread.id),
                            thread,
                            on_select_thread,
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
    on_select_thread: EventHandler<String>,
) -> Element {
    let row_class = if selected {
        "w-full rounded text-left bg-panel-soft px-2 py-1 text-xs text-ink"
    } else {
        "w-full rounded text-left px-2 py-1 text-xs text-muted hover:bg-panel-soft hover:text-ink"
    };

    let age = relative_time(thread.updated_at);

    rsx! {
        button {
            class: "{row_class}",
            onclick: move |_| on_select_thread.call(thread.id.clone()),
            div { class: "flex min-w-0 items-center gap-2",
                div { class: "min-w-0 flex-1 truncate leading-5", "{thread.title}" }
                if !age.is_empty() {
                    div { class: "shrink-0 text-[11px] tabular-nums text-faint", "{age}" }
                }
            }
        }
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
            threads.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
            ConversationProject {
                label: project_label(&cwd),
                cwd,
                threads,
            }
        })
        .collect();
    projects.sort_by(|a, b| {
        let a_time = a.threads.first().map(|t| t.updated_at).unwrap_or_default();
        let b_time = b.threads.first().map(|t| t.updated_at).unwrap_or_default();
        b_time.cmp(&a_time)
    });
    projects
}

fn project_label(cwd: &str) -> String {
    cwd.rsplit('/')
        .find(|part| !part.is_empty())
        .unwrap_or("No project")
        .to_string()
}

fn relative_time(timestamp: i64) -> String {
    if timestamp <= 0 {
        return String::new();
    }
    let now = now_seconds();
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
