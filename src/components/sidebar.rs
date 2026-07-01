use crate::types::{ConversationProject, ConversationSummary};
use dioxus::prelude::*;
use std::collections::BTreeMap;

#[component]
pub fn Sidebar(
    conversations: Vec<ConversationSummary>,
    selected_thread_id: Option<String>,
    list_error: Option<String>,
    on_select_thread: EventHandler<String>,
) -> Element {
    let projects = group_projects(&conversations);

    rsx! {
        aside { class: "hidden lg:flex lg:flex-col w-[300px] border-r border-line-soft bg-code h-screen sticky top-0 overflow-y-auto",
            div { class: "px-4 py-4",
                div { class: "text-sm font-semibold text-ink", "Codex Fast UI" }
                div { class: "mt-1 text-xs text-muted", "app-server conversations" }
            }

            if let Some(err) = list_error {
                div { class: "mx-4 mb-3 rounded border border-line-soft bg-panel px-3 py-2 text-xs text-muted",
                    "App-server unavailable. Showing fixture fallback."
                    div { class: "mt-1 line-clamp-3 text-faint", "{err}" }
                }
            }

            nav { class: "px-2 pb-6",
                if projects.is_empty() {
                    div { class: "px-2 py-3 text-xs text-muted",
                        "No app-server conversations loaded."
                    }
                }
                for project in projects {
                    ProjectGroup {
                        project,
                        selected_thread_id: selected_thread_id.clone(),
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
    on_select_thread: EventHandler<String>,
) -> Element {
    rsx! {
        section { class: "mb-4",
            div { class: "px-2 pb-1",
                div { class: "truncate text-[11px] font-medium uppercase text-muted", "{project.label}" }
                div { class: "truncate text-[11px] text-faint", "{project.cwd}" }
            }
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

#[component]
fn ThreadRow(
    thread: ConversationSummary,
    selected: bool,
    on_select_thread: EventHandler<String>,
) -> Element {
    let row_class = if selected {
        "w-full rounded text-left bg-panel-soft px-2 py-2 text-ink"
    } else {
        "w-full rounded text-left px-2 py-2 text-muted hover:bg-panel-soft hover:text-ink"
    };
    let age = relative_time(thread.updated_at);

    rsx! {
        button {
            class: "{row_class}",
            onclick: move |_| on_select_thread.call(thread.id.clone()),
            div { class: "flex items-start justify-between gap-2",
                div { class: "min-w-0 flex-1",
                    div { class: "line-clamp-2 text-xs leading-4", "{thread.title}" }
                    if !thread.preview.trim().is_empty() {
                        div { class: "mt-0.5 line-clamp-2 text-[11px] leading-4 text-faint", "{thread.preview}" }
                    }
                }
                div { class: "shrink-0 pt-0.5 text-[10px] text-faint", "{age}" }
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
    let now = js_now_seconds();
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
fn js_now_seconds() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

#[cfg(not(target_arch = "wasm32"))]
fn js_now_seconds() -> i64 {
    0
}
