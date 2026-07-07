use dioxus::prelude::*;
use std::collections::{HashMap, HashSet};

use crate::types::CollabAgentState;

#[component]
pub fn CollabAgentView(
    tool: String,
    status: String,
    receiver_thread_ids: Vec<String>,
    prompt: Option<String>,
    model: Option<String>,
    reasoning_effort: Option<String>,
    agents_states: HashMap<String, CollabAgentState>,
) -> Element {
    let Some(label) = collab_agent_label(
        &tool,
        &status,
        &receiver_thread_ids,
        model.as_deref(),
        reasoning_effort.as_deref(),
    ) else {
        return rsx! {};
    };
    let details = collab_agent_detail_lines(
        &tool,
        prompt.as_deref(),
        &receiver_thread_ids,
        &agents_states,
    );
    let show_dot = collab_agent_status_running(&status) || collab_agent_status_failed(&status);
    let dot_class = if collab_agent_status_failed(&status) {
        "bg-bad"
    } else if collab_agent_status_running(&status) {
        "bg-warn"
    } else {
        ""
    };

    rsx! {
        article { class: "px-2",
            div { class: "rounded px-2 py-1 text-xs text-muted",
                div { class: "flex items-center gap-2",
                    if show_dot { span { class: "inline-block size-2 shrink-0 rounded-full {dot_class}" } }
                    span { "{label}" }
                }
                if !details.is_empty() {
                    div { class: "mt-1 space-y-0.5 pl-4 text-[11px] text-faint",
                        for (detail_index, detail) in details.into_iter().enumerate() {
                            div {
                                key: "{detail_index}:{detail}",
                                "{detail}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn SubAgentActivityView(kind: String, agent_path: String) -> Element {
    let label = sub_agent_activity_label(&kind, &agent_path);
    rsx! {
        article { class: "px-2",
            div { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted",
                span { "{label}" }
            }
        }
    }
}

// Ported label behavior from upstream TUI:
// https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/multi_agents.rs#L203-L279
// https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/multi_agents.rs#L331-L454
fn collab_agent_label(
    tool: &str,
    status: &str,
    receiver_thread_ids: &[String],
    model: Option<&str>,
    reasoning_effort: Option<&str>,
) -> Option<String> {
    let receiver = first_agent_label(receiver_thread_ids);
    match normalized_token(tool).as_str() {
        "spawnagent" | "spawn" => {
            if collab_agent_status_running(status) {
                return None;
            }
            if receiver_thread_ids.is_empty() {
                Some("Agent spawn failed".to_string())
            } else {
                Some(format!(
                    "Spawned {}{}",
                    receiver,
                    spawn_request_suffix(model, reasoning_effort)
                ))
            }
        }
        "sendinput" | "interact" | "interaction" => {
            if collab_agent_status_running(status) {
                None
            } else {
                Some(format!("Sent input to {receiver}"))
            }
        }
        "resumeagent" | "resume" => {
            if collab_agent_status_running(status) {
                Some(format!("Resuming {receiver}"))
            } else {
                Some(format!("Resumed {receiver}"))
            }
        }
        "wait" => {
            if collab_agent_status_running(status) {
                Some(waiting_label(receiver_thread_ids))
            } else {
                Some("Finished waiting".to_string())
            }
        }
        "closeagent" | "close" => {
            if collab_agent_status_running(status) {
                None
            } else {
                Some(format!("Closed {receiver}"))
            }
        }
        _ => Some(format!("Agent: {}", tool.trim())),
    }
}

fn collab_agent_detail_lines(
    tool: &str,
    prompt: Option<&str>,
    receiver_thread_ids: &[String],
    agents_states: &HashMap<String, CollabAgentState>,
) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(prompt) = prompt.and_then(prompt_preview) {
        lines.push(prompt);
    }
    if normalized_token(tool) == "wait" && !agents_states.is_empty() {
        lines.extend(wait_complete_lines(receiver_thread_ids, agents_states));
    }
    lines
}

fn wait_complete_lines(
    receiver_thread_ids: &[String],
    agents_states: &HashMap<String, CollabAgentState>,
) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut lines = receiver_thread_ids
        .iter()
        .filter_map(|thread_id| {
            let state = agents_states.get(thread_id)?;
            seen.insert(thread_id.clone());
            Some(format!("{thread_id}: {}", agent_state_summary(state)))
        })
        .collect::<Vec<_>>();

    let mut extras = agents_states
        .iter()
        .filter(|(thread_id, _)| !seen.contains(*thread_id))
        .map(|(thread_id, state)| format!("{thread_id}: {}", agent_state_summary(state)))
        .collect::<Vec<_>>();
    extras.sort();
    lines.extend(extras);

    if lines.is_empty() {
        vec!["No agents completed yet".to_string()]
    } else {
        lines
    }
}

fn agent_state_summary(state: &CollabAgentState) -> String {
    let message = state
        .message
        .as_deref()
        .map(compact_preview)
        .filter(|message| !message.is_empty());
    match normalized_token(&state.status).as_str() {
        "pendinginit" => "Pending init".to_string(),
        "running" => "Running".to_string(),
        "interrupted" => "Interrupted".to_string(),
        "completed" => message
            .map(|message| format!("Completed - {message}"))
            .unwrap_or_else(|| "Completed".to_string()),
        "errored" | "error" | "failed" => message
            .map(|message| format!("Error - {message}"))
            .unwrap_or_else(|| "Error".to_string()),
        "shutdown" => "Shutdown".to_string(),
        "notfound" => "Not found".to_string(),
        "" => "Unknown".to_string(),
        _ => state.status.clone(),
    }
}

// Ported label behavior from upstream TUI:
// https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/multi_agents.rs#L311-L317
fn sub_agent_activity_label(kind: &str, agent_path: &str) -> String {
    let path = if agent_path.trim().is_empty() {
        "agent"
    } else {
        agent_path.trim()
    };
    match normalized_token(kind).as_str() {
        "started" | "start" => format!("Started `{path}`"),
        "interacted" | "interaction" => format!("Interacted with `{path}`"),
        "interrupted" | "interrupt" => format!("Interrupted `{path}`"),
        _ => kind.to_string(),
    }
}

fn waiting_label(receiver_thread_ids: &[String]) -> String {
    match receiver_thread_ids {
        [] => "Waiting for agents".to_string(),
        [thread_id] => format!("Waiting for {thread_id}"),
        ids => format!("Waiting for {} agents", ids.len()),
    }
}

fn first_agent_label(receiver_thread_ids: &[String]) -> String {
    receiver_thread_ids
        .first()
        .map(String::as_str)
        .filter(|id| !id.trim().is_empty())
        .unwrap_or("agent")
        .to_string()
}

fn spawn_request_suffix(model: Option<&str>, reasoning_effort: Option<&str>) -> String {
    let parts = [model, reasoning_effort]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join(" "))
    }
}

fn prompt_preview(prompt: &str) -> Option<String> {
    let preview = compact_preview(prompt);
    (!preview.is_empty()).then_some(preview)
}

fn compact_preview(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= 120 {
        collapsed
    } else {
        let mut preview = collapsed.chars().take(117).collect::<String>();
        preview.push_str("...");
        preview
    }
}

fn collab_agent_status_running(status: &str) -> bool {
    matches!(
        normalized_token(status).as_str(),
        "inprogress" | "running" | "pending"
    )
}

fn collab_agent_status_failed(status: &str) -> bool {
    matches!(
        normalized_token(status).as_str(),
        "failed" | "error" | "errored"
    )
}

fn normalized_token(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod agent_test {
    use super::{
        agent_state_summary, collab_agent_detail_lines, collab_agent_label,
        sub_agent_activity_label,
    };
    use crate::types::CollabAgentState;
    use std::collections::HashMap;

    #[test]
    fn collab_agent_label_matches_tui_visibility_rules() {
        let label = collab_agent_label(
            "spawnAgent",
            "completed",
            &["agent-1".to_string()],
            Some("gpt-5.4-mini"),
            Some("low"),
        );
        assert_eq!(
            label,
            Some("Spawned agent-1 (gpt-5.4-mini low)".to_string())
        );
        assert_ne!(label.as_deref(), Some("Agent: spawnAgent"));
        assert_eq!(
            collab_agent_label("spawnAgent", "inProgress", &[], None, None),
            None
        );
        assert_eq!(
            collab_agent_label(
                "sendInput",
                "inProgress",
                &["agent-1".to_string()],
                None,
                None
            ),
            None
        );
        assert_eq!(
            collab_agent_label(
                "closeAgent",
                "inProgress",
                &["agent-1".to_string()],
                None,
                None
            ),
            None
        );
        assert_eq!(
            collab_agent_label(
                "wait",
                "inProgress",
                &["a".to_string(), "b".to_string()],
                None,
                None
            ),
            Some("Waiting for 2 agents".to_string())
        );
        assert_eq!(
            collab_agent_label("wait", "completed", &["a".to_string()], None, None),
            Some("Finished waiting".to_string())
        );
        assert_eq!(
            collab_agent_label(
                "resumeAgent",
                "inProgress",
                &["agent-1".to_string()],
                None,
                None
            ),
            Some("Resuming agent-1".to_string())
        );
        assert_eq!(
            collab_agent_label("spawnAgent", "completed", &[], None, None),
            Some("Agent spawn failed".to_string())
        );
        assert_eq!(
            collab_agent_label(
                "interaction",
                "completed",
                &["agent-1".to_string()],
                None,
                None
            ),
            Some("Sent input to agent-1".to_string())
        );
        assert_eq!(
            collab_agent_label(
                "resumeAgent",
                "completed",
                &["agent-1".to_string()],
                None,
                None
            ),
            Some("Resumed agent-1".to_string())
        );
        assert_eq!(
            collab_agent_label("wait", "inProgress", &[], None, None),
            Some("Waiting for agents".to_string())
        );
        assert_eq!(
            collab_agent_label("unknownTool", "completed", &[], None, None),
            Some("Agent: unknownTool".to_string())
        );
    }

    #[test]
    fn collab_agent_detail_lines_preserve_prompt_and_agent_states() {
        let mut states = HashMap::new();
        states.insert(
            "agent-2".to_string(),
            CollabAgentState {
                status: "errored".to_string(),
                message: Some("tool timeout".to_string()),
            },
        );
        states.insert(
            "agent-1".to_string(),
            CollabAgentState {
                status: "completed".to_string(),
                message: Some("39916800".to_string()),
            },
        );

        assert_eq!(
            collab_agent_detail_lines(
                "wait",
                Some("  please inspect\nfiles  "),
                &["agent-1".to_string()],
                &states
            ),
            vec![
                "please inspect files".to_string(),
                "agent-1: Completed - 39916800".to_string(),
                "agent-2: Error - tool timeout".to_string(),
            ]
        );
    }

    #[test]
    fn sub_agent_activity_label_matches_tui_text() {
        assert_eq!(
            sub_agent_activity_label("started", "explorer"),
            "Started `explorer`"
        );
        assert_eq!(
            sub_agent_activity_label("interacted", "explorer"),
            "Interacted with `explorer`"
        );
        assert_eq!(
            sub_agent_activity_label("interrupted", "explorer"),
            "Interrupted `explorer`"
        );
    }

    #[test]
    fn agent_state_summary_matches_tui_status_words() {
        let cases = [
            ("pendingInit", None, "Pending init"),
            ("running", None, "Running"),
            ("interrupted", None, "Interrupted"),
            ("completed", None, "Completed"),
            ("completed", Some("done"), "Completed - done"),
            ("errored", Some("tool timeout"), "Error - tool timeout"),
            ("error", None, "Error"),
            ("failed", None, "Error"),
            ("shutdown", None, "Shutdown"),
            ("notFound", None, "Not found"),
            ("", None, "Unknown"),
            ("customStatus", None, "customStatus"),
        ];

        for (status, message, expected) in cases {
            assert_eq!(
                agent_state_summary(&CollabAgentState {
                    status: status.to_string(),
                    message: message.map(str::to_string),
                }),
                expected
            );
        }
    }
}
