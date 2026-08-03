use super::{
    composer_is_disabled, composer_overlay_class, composer_shell_class, conversation_body_class,
    conversation_content_class, conversation_scroll_class, empty_thread_is_loading,
    empty_thread_message, header_actions_menu_position_class, header_actions_trigger_class,
    header_bar_class, header_title_class, notice_class, pending_request_has_fallback_action,
    scroll_to_bottom_button_class, scroll_to_bottom_button_should_render, selected_project_label,
    show_centered_composer, split_turn_work_items, status_dot_class, stop_turn_action,
    suppress_duplicate_work_status, thread_header_title, thread_item_key, turn_active_elapsed_ms,
    turn_container_class, turn_display_items, turn_has_inline_user_message,
    turn_has_steering_message, turn_key, turn_navigation_key, turn_status_line,
    turn_work_summary_label, visible_header_thread_status, AppNoticeTone,
};
use crate::components::composer::SelectChoice;
use crate::types::{PendingAppRequest, PendingAppRequestKind, ThreadItem, Turn, UserInput};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
#[test]
fn native_scroll_button_follows_native_visibility_state() {
    assert!(scroll_to_bottom_button_should_render(true));
    assert!(!scroll_to_bottom_button_should_render(false));
}

fn render_turn_html(turn: Turn) -> String {
    render_turn_html_with_thread_status(turn, "running")
}

fn render_turn_html_with_thread_status(turn: Turn, thread_status: &str) -> String {
    dioxus_ssr::render_element(rsx! {
        super::TurnView {
            turn,
            turn_index: 0,
            is_last: true,
            thread_status: Some(thread_status.to_string()),
            current_time_ms: 1_000,
        }
    })
}

fn count_html_occurrences(html: &str, needle: &str) -> usize {
    html.match_indices(needle).count()
}

fn recorded_steer_replay_turn() -> Turn {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/steer-thread-read-snapshot.json"
    ))
    .expect("steer replay fixture should be valid json");
    let turn = fixture
        .get("turns")
        .and_then(Value::as_array)
        .and_then(|turns| turns.first())
        .expect("steer replay fixture should contain one turn");
    let items = turn
        .get("items")
        .and_then(Value::as_array)
        .expect("steer replay turn should contain items")
        .iter()
        .map(recorded_steer_replay_item)
        .collect();

    Turn {
        user_message: None,
        user_inputs: Vec::new(),
        items,
        turn_id: turn.get("id").and_then(Value::as_str).map(str::to_string),
        status: turn
            .get("status")
            .and_then(Value::as_str)
            .map(str::to_string),
        work_duration_ms: turn.get("durationMs").and_then(Value::as_i64),
        active_started_at_ms: None,
    }
}

fn recorded_steer_replay_item(item: &Value) -> ThreadItem {
    let id = item
        .get("id")
        .and_then(Value::as_str)
        .expect("fixture item should have id")
        .to_string();
    match item.get("type").and_then(Value::as_str) {
        Some("userMessage") => ThreadItem::UserMessage {
            id,
            client_id: item
                .get("clientId")
                .and_then(Value::as_str)
                .map(str::to_string),
            content: recorded_steer_replay_content(item),
        },
        Some("agentMessage") => ThreadItem::AgentMessage {
            id,
            text: item
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            phase: item
                .get("phase")
                .and_then(Value::as_str)
                .map(str::to_string),
        },
        item_type => panic!("unsupported fixture item type: {item_type:?}"),
    }
}

fn recorded_steer_replay_content(item: &Value) -> Vec<UserInput> {
    item.get("content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|input| match input.get("type").and_then(Value::as_str) {
            Some("text") => Some(UserInput::Text {
                text: input
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                text_elements: Vec::new(),
            }),
            _ => None,
        })
        .collect()
}

#[test]
fn status_dot_highlights_active_states() {
    assert!(status_dot_class("running").contains("bg-warn"));
    assert!(status_dot_class("waiting on approval").contains("bg-warn"));
    assert!(status_dot_class("system error").contains("bg-bad"));
    assert!(status_dot_class("idle").contains("bg-muted"));
}

#[test]
fn notice_class_distinguishes_info_and_error() {
    assert!(notice_class(&AppNoticeTone::Info).contains("text-ink"));
    assert!(notice_class(&AppNoticeTone::Error).contains("text-bad"));
}

#[test]
fn known_pending_request_kinds_do_not_get_fake_fallback_actions() {
    let base = PendingAppRequest {
        request_id: 1,
        method: "unknown/request".to_string(),
        title: "Unknown request".to_string(),
        body: "Unknown request payload".to_string(),
        thread_id: Some("thread-1".to_string()),
        turn_id: None,
        item_id: None,
        kind: PendingAppRequestKind::Raw {
            method: "raw".into(),
        },
        raw_params: json!({"x": 1}),
    };

    let raw = PendingAppRequest {
        kind: PendingAppRequestKind::Raw {
            method: "unknown/request".to_string(),
        },
        ..base.clone()
    };
    let command = PendingAppRequest {
        kind: PendingAppRequestKind::CommandApproval {
            command: "cargo test".to_string(),
            cwd: Some("/workspace".to_string()),
            reason: Some("needs approval".to_string()),
            decisions: vec!["accept".to_string(), "decline".to_string()],
        },
        ..base.clone()
    };
    let file_change = PendingAppRequest {
        kind: PendingAppRequestKind::FileChangeApproval {
            reason: Some("patch".to_string()),
            grant_root: Some("/workspace".to_string()),
            decisions: vec!["accept".to_string(), "decline".to_string()],
        },
        ..base.clone()
    };
    let user_input = PendingAppRequest {
        kind: PendingAppRequestKind::RequestUserInput {
            questions: Vec::new(),
            auto_resolution_ms: None,
        },
        ..base
    };

    assert!(!pending_request_has_fallback_action(&raw));
    assert!(!pending_request_has_fallback_action(&command));
    assert!(!pending_request_has_fallback_action(&file_change));
    assert!(!pending_request_has_fallback_action(&user_input));
}

#[test]
fn pending_request_fallback_action_is_limited_to_implicit_approval_surfaces() {
    let base = PendingAppRequest {
        request_id: 1,
        method: "request".to_string(),
        title: "Request".to_string(),
        body: "Request payload".to_string(),
        thread_id: Some("thread-1".to_string()),
        turn_id: None,
        item_id: None,
        kind: PendingAppRequestKind::Raw {
            method: "raw".into(),
        },
        raw_params: json!({}),
    };

    let permissions = PendingAppRequest {
        kind: PendingAppRequestKind::PermissionsApproval {
            reason: Some("needs permission".to_string()),
        },
        ..base.clone()
    };
    let elicitation = PendingAppRequest {
        kind: PendingAppRequestKind::McpElicitation {
            server_name: Some("server".to_string()),
            message: Some("Need input".to_string()),
        },
        ..base
    };

    assert!(pending_request_has_fallback_action(&permissions));
    assert!(pending_request_has_fallback_action(&elicitation));
}

#[test]
fn stop_turn_action_targets_last_active_turn() {
    let turns = vec![Turn {
        user_message: None,
        user_inputs: Vec::new(),
        items: Vec::new(),
        turn_id: Some("turn-1".to_string()),
        status: None,
        work_duration_ms: None,
        active_started_at_ms: Some(1_000),
    }];

    let action = stop_turn_action(Some("thread-1"), &turns, Some("running")).unwrap();
    assert_eq!(action.thread_id, "thread-1");
    assert_eq!(action.turn_id, "turn-1");
}

#[test]
fn stop_turn_action_requires_thread_turn_and_active_status() {
    let idle_turn = Turn {
        user_message: None,
        user_inputs: Vec::new(),
        items: Vec::new(),
        turn_id: Some("turn-1".to_string()),
        status: Some("completed".to_string()),
        work_duration_ms: None,
        active_started_at_ms: None,
    };

    assert_eq!(
        stop_turn_action(Some("thread-1"), &[], Some("running")),
        None
    );
    assert_eq!(
        stop_turn_action(None, std::slice::from_ref(&idle_turn), Some("running")),
        None
    );
    assert_eq!(
        stop_turn_action(Some("thread-1"), &[idle_turn], Some("idle")),
        None
    );
}

#[test]
fn stop_turn_action_does_not_target_completed_turn_from_stale_thread_status() {
    let completed_turn = Turn {
        user_message: None,
        user_inputs: Vec::new(),
        items: Vec::new(),
        turn_id: Some("turn-1".to_string()),
        status: Some("completed".to_string()),
        work_duration_ms: Some(1_000),
        active_started_at_ms: None,
    };

    assert_eq!(
        stop_turn_action(Some("thread-1"), &[completed_turn], Some("running")),
        None
    );
}

#[test]
fn stop_turn_action_uses_interruptible_thread_status() {
    let turn = Turn {
        user_message: None,
        user_inputs: Vec::new(),
        items: Vec::new(),
        turn_id: Some("turn-1".to_string()),
        status: None,
        work_duration_ms: None,
        active_started_at_ms: None,
    };

    let action = stop_turn_action(Some("thread-1"), &[turn], Some("running")).unwrap();
    assert_eq!(action.thread_id, "thread-1");
    assert_eq!(action.turn_id, "turn-1");
}

#[test]
fn user_turn_navigation_key_prefers_turn_id() {
    let with_id = Turn {
        user_message: Some("hello".to_string()),
        user_inputs: Vec::new(),
        items: Vec::new(),
        turn_id: Some("turn-1".to_string()),
        status: None,
        work_duration_ms: None,
        active_started_at_ms: None,
    };
    let without_id = Turn {
        turn_id: None,
        ..with_id.clone()
    };

    assert_eq!(turn_navigation_key(&with_id, 3), "user-turn:turn-1");
    assert_eq!(turn_navigation_key(&without_id, 3), "user-turn-index:3");
}

#[test]
fn turn_key_prefers_steering_restore_message_id() {
    let turn = Turn {
        user_message: None,
        user_inputs: Vec::new(),
        items: vec![crate::types::ThreadItem::SteeringUserMessage {
            id: "steer-1".to_string(),
            restore_message_id: "restore-1".to_string(),
            content: Vec::new(),
        }],
        turn_id: Some("turn-1".to_string()),
        status: None,
        work_duration_ms: None,
        active_started_at_ms: None,
    };

    assert_eq!(turn_key(&turn, 3), "turn:restore-1");
    assert_eq!(turn_navigation_key(&turn, 3), "user-turn:restore-1");
}

#[test]
fn steering_items_are_rendered_after_normal_turn_items() {
    let turn = Turn {
        user_message: Some("hello".to_string()),
        user_inputs: Vec::new(),
        items: vec![
            crate::types::ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "first".to_string(),
                phase: None,
            },
            crate::types::ThreadItem::SteeringUserMessage {
                id: "steer-1".to_string(),
                restore_message_id: "restore-1".to_string(),
                content: Vec::new(),
            },
            crate::types::ThreadItem::AgentMessage {
                id: "agent-2".to_string(),
                text: "second".to_string(),
                phase: None,
            },
        ],
        turn_id: Some("turn-1".to_string()),
        status: None,
        work_duration_ms: None,
        active_started_at_ms: None,
    };

    assert!(turn_has_steering_message(&turn));
    let items = turn_display_items(&turn);
    assert!(matches!(
        &items[0],
        crate::types::ThreadItem::AgentMessage { id, .. } if id == "agent-1"
    ));
    assert!(matches!(
        &items[1],
        crate::types::ThreadItem::SteeringUserMessage { id, .. } if id == "steer-1"
    ));
    assert!(matches!(
        &items[2],
        crate::types::ThreadItem::Steered { id } if id == "inferred-steered:turn-1"
    ));
    assert!(matches!(
        &items[3],
        crate::types::ThreadItem::AgentMessage { id, .. } if id == "agent-2"
    ));
}

#[test]
fn explicit_steering_message_keeps_consumed_marker_when_present() {
    let turn = Turn {
        user_message: Some("hello".to_string()),
        user_inputs: Vec::new(),
        items: vec![
            crate::types::ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "first".to_string(),
                phase: None,
            },
            crate::types::ThreadItem::SteeringUserMessage {
                id: "steer-1".to_string(),
                restore_message_id: "restore-1".to_string(),
                content: vec![UserInput::Text {
                    text: "change course".to_string(),
                    text_elements: Vec::new(),
                }],
            },
            crate::types::ThreadItem::Steered {
                id: "steered-1".to_string(),
            },
        ],
        turn_id: Some("turn-1".to_string()),
        status: None,
        work_duration_ms: None,
        active_started_at_ms: None,
    };

    let items = turn_display_items(&turn);
    assert_eq!(items.len(), 3);
    assert!(matches!(
        &items[0],
        crate::types::ThreadItem::AgentMessage { id, .. } if id == "agent-1"
    ));
    assert!(matches!(
        &items[1],
        crate::types::ThreadItem::SteeringUserMessage { id, .. } if id == "steer-1"
    ));
    assert!(matches!(
        &items[2],
        crate::types::ThreadItem::Steered { id } if id == "steered-1"
    ));
}

#[test]
fn pending_explicit_steer_bubble_does_not_show_consumed_label() {
    let turn = Turn {
        user_message: Some("generate long poem".to_string()),
        user_inputs: Vec::new(),
        items: vec![
            crate::types::ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "generated response before steer".to_string(),
                phase: None,
            },
            crate::types::ThreadItem::SteeringUserMessage {
                id: "server-steer-1".to_string(),
                restore_message_id: "restore-1".to_string(),
                content: vec![UserInput::Text {
                    text: "stop".to_string(),
                    text_elements: Vec::new(),
                }],
            },
        ],
        turn_id: Some("turn-1".to_string()),
        status: Some("running".to_string()),
        work_duration_ms: None,
        active_started_at_ms: Some(0),
    };

    let html = render_turn_html(turn);

    assert_eq!(count_html_occurrences(&html, ">stop<"), 1, "{html}");
    assert!(!html.contains("Steered conversation"), "{html}");
}

#[test]
fn rendered_turn_dedupes_transient_plain_and_explicit_steer_bubbles() {
    let turn = Turn {
        user_message: Some("generate long poem".to_string()),
        user_inputs: Vec::new(),
        items: vec![
            crate::types::ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "generated response before steer".to_string(),
                phase: None,
            },
            crate::types::ThreadItem::UserMessage {
                id: "local-steer-1".to_string(),
                client_id: Some("ui-1".to_string()),
                content: vec![UserInput::Text {
                    text: "stop".to_string(),
                    text_elements: Vec::new(),
                }],
            },
            crate::types::ThreadItem::SteeringUserMessage {
                id: "server-steer-1".to_string(),
                restore_message_id: "restore-1".to_string(),
                content: vec![UserInput::Text {
                    text: "stop".to_string(),
                    text_elements: Vec::new(),
                }],
            },
            crate::types::ThreadItem::Steered {
                id: "steered-1".to_string(),
            },
        ],
        turn_id: Some("turn-1".to_string()),
        status: Some("running".to_string()),
        work_duration_ms: None,
        active_started_at_ms: Some(0),
    };

    let html = render_turn_html(turn);

    assert_eq!(
        count_html_occurrences(&html, r#"data-testid="user-message-bubble""#),
        2,
        "{html}"
    );
    assert_eq!(count_html_occurrences(&html, ">stop<"), 1, "{html}");
    let response_index = html
        .find("generated response before steer")
        .expect("rendered response should be visible");
    let steer_index = html.find(">stop<").expect("steer bubble should be visible");
    let label_index = html
        .find("Steered conversation")
        .expect("steer label should be visible");
    assert!(response_index < steer_index, "{html}");
    assert!(steer_index < label_index, "{html}");
}

#[test]
fn steered_items_are_treated_like_steering_notes() {
    let turn = Turn {
        user_message: Some("hello".to_string()),
        user_inputs: Vec::new(),
        items: vec![
            crate::types::ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "first".to_string(),
                phase: None,
            },
            crate::types::ThreadItem::Steered {
                id: "steered-1".to_string(),
            },
        ],
        turn_id: Some("turn-1".to_string()),
        status: None,
        work_duration_ms: None,
        active_started_at_ms: None,
    };

    assert!(turn_has_steering_message(&turn));
    let items = turn_display_items(&turn);
    assert!(matches!(
        &items[1],
        crate::types::ThreadItem::UserMessage { id, .. } if id == "field-steer:turn-1"
    ));
    assert!(matches!(
        &items[2],
        crate::types::ThreadItem::Steered { id } if id == "steered-1"
    ));
}

#[test]
fn rendered_turn_keeps_followup_bubble_under_growing_response() {
    let turn = Turn {
        user_message: Some("generate long poem".to_string()),
        user_inputs: Vec::new(),
        items: vec![
            crate::types::ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "first generated chunk".to_string(),
                phase: None,
            },
            crate::types::ThreadItem::UserMessage {
                id: "user-2".to_string(),
                client_id: Some("ui-1".to_string()),
                content: vec![UserInput::Text {
                    text: "stop".to_string(),
                    text_elements: Vec::new(),
                }],
            },
            crate::types::ThreadItem::AgentMessage {
                id: "agent-2".to_string(),
                text: "later generated chunk".to_string(),
                phase: None,
            },
        ],
        turn_id: Some("turn-1".to_string()),
        status: Some("running".to_string()),
        work_duration_ms: None,
        active_started_at_ms: Some(0),
    };

    let html = render_turn_html(turn);
    let first_chunk_index = html
        .find("first generated chunk")
        .expect("first response chunk should be visible");
    let steer_index = html.find(">stop<").expect("steer bubble should be visible");
    let label_index = html
        .find("Steered conversation")
        .expect("steer label should be visible");
    let later_chunk_index = html
        .find("later generated chunk")
        .expect("later response chunk should be visible");

    assert!(first_chunk_index < steer_index, "{html}");
    assert!(steer_index < label_index, "{html}");
    assert!(label_index < later_chunk_index, "{html}");
    assert_eq!(count_html_occurrences(&html, ">stop<"), 1, "{html}");
}

#[test]
fn rendered_turn_moves_field_steer_bubble_under_response() {
    let turn = Turn {
        user_message: Some("test".to_string()),
        user_inputs: Vec::new(),
        items: vec![
            crate::types::ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "partial response before steer".to_string(),
                phase: None,
            },
            crate::types::ThreadItem::Steered {
                id: "steered-1".to_string(),
            },
            crate::types::ThreadItem::AgentMessage {
                id: "agent-2".to_string(),
                text: "response after steer".to_string(),
                phase: None,
            },
        ],
        turn_id: Some("turn-1".to_string()),
        status: Some("running".to_string()),
        work_duration_ms: None,
        active_started_at_ms: Some(0),
    };

    let html = render_turn_html(turn);
    let before_response_index = html
        .find("partial response before steer")
        .expect("response before steer should be visible");
    let steer_index = html.find(">test<").expect("steer bubble should be visible");
    let label_index = html
        .find("Steered conversation")
        .expect("steer label should be visible");
    let after_response_index = html
        .find("response after steer")
        .expect("response after steer should be visible");

    assert!(before_response_index < steer_index, "{html}");
    assert!(steer_index < label_index, "{html}");
    assert!(label_index < after_response_index, "{html}");
    assert_eq!(count_html_occurrences(&html, ">test<"), 1, "{html}");
}

#[test]
fn user_messages_after_agent_response_are_rendered_as_steering_followups() {
    let turn = Turn {
        user_message: Some("generate long poem".to_string()),
        user_inputs: Vec::new(),
        items: vec![
            crate::types::ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "first generated chunk".to_string(),
                phase: None,
            },
            crate::types::ThreadItem::UserMessage {
                id: "user-2".to_string(),
                client_id: Some("ui-1783487035849".to_string()),
                content: vec![crate::types::UserInput::Text {
                    text: "stop".to_string(),
                    text_elements: Vec::new(),
                }],
            },
            crate::types::ThreadItem::UserMessage {
                id: "user-3".to_string(),
                client_id: Some("ui-1783487045602".to_string()),
                content: vec![crate::types::UserInput::Text {
                    text: "stop again".to_string(),
                    text_elements: Vec::new(),
                }],
            },
            crate::types::ThreadItem::AgentMessage {
                id: "agent-2".to_string(),
                text: "final generated chunk".to_string(),
                phase: None,
            },
        ],
        turn_id: Some("turn-1".to_string()),
        status: Some("running".to_string()),
        work_duration_ms: None,
        active_started_at_ms: None,
    };

    assert!(turn_has_steering_message(&turn));
    let items = turn_display_items(&turn);
    assert!(matches!(
        &items[0],
        crate::types::ThreadItem::AgentMessage { id, .. } if id == "agent-1"
    ));
    assert!(matches!(
        &items[1],
        crate::types::ThreadItem::UserMessage { id, .. } if id == "user-2"
    ));
    assert!(matches!(
        &items[2],
        crate::types::ThreadItem::UserMessage { id, .. } if id == "user-3"
    ));
    assert!(matches!(
        &items[3],
        crate::types::ThreadItem::Steered { id } if id == "inferred-steered:turn-1"
    ));
    assert!(matches!(
        &items[4],
        crate::types::ThreadItem::AgentMessage { id, .. } if id == "agent-2"
    ));
}

#[test]
fn recorded_steer_replay_renders_followup_bubbles_under_generated_response() {
    let turn = recorded_steer_replay_turn();

    assert!(turn_has_inline_user_message(&turn));
    assert!(turn_has_steering_message(&turn));
    let items = turn_display_items(&turn);

    assert!(matches!(
        &items[0],
        crate::types::ThreadItem::UserMessage { id, .. } if id == "item-56"
    ));
    assert!(matches!(
        &items[1],
        crate::types::ThreadItem::AgentMessage { id, .. } if id == "item-57"
    ));
    assert!(matches!(
        &items[2],
        crate::types::ThreadItem::UserMessage { id, .. } if id == "item-58"
    ));
    assert!(matches!(
        &items[3],
        crate::types::ThreadItem::UserMessage { id, .. } if id == "item-59"
    ));
    assert!(matches!(
        &items[4],
        crate::types::ThreadItem::Steered { id } if id == "inferred-steered:019f401c-6ec3-7271-b4ed-8d7153302f44"
    ));
    assert!(matches!(
        &items[5],
        crate::types::ThreadItem::AgentMessage { id, .. } if id == "item-60"
    ));
}

#[test]
fn late_user_followup_does_not_hide_field_user_message() {
    let turn = Turn {
        user_message: Some("generate long poem".to_string()),
        user_inputs: Vec::new(),
        items: vec![
            crate::types::ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "first generated chunk".to_string(),
                phase: None,
            },
            crate::types::ThreadItem::UserMessage {
                id: "user-2".to_string(),
                client_id: Some("ui-1783487035849".to_string()),
                content: vec![crate::types::UserInput::Text {
                    text: "stop".to_string(),
                    text_elements: Vec::new(),
                }],
            },
        ],
        turn_id: Some("turn-1".to_string()),
        status: Some("running".to_string()),
        work_duration_ms: None,
        active_started_at_ms: None,
    };

    assert!(turn_has_steering_message(&turn));
    assert!(!turn_has_inline_user_message(&turn));
}

#[test]
fn steering_message_and_steered_marker_have_distinct_keys() {
    let steering_message = crate::types::ThreadItem::SteeringUserMessage {
        id: "steer-1".to_string(),
        restore_message_id: "restore-1".to_string(),
        content: Vec::new(),
    };
    let steered_marker = crate::types::ThreadItem::Steered {
        id: "steer-1".to_string(),
    };

    assert_ne!(
        thread_item_key(&steering_message, 0),
        thread_item_key(&steered_marker, 1)
    );
}

#[test]
fn visible_header_thread_status_hides_idle() {
    assert_eq!(visible_header_thread_status(None), None);
    assert_eq!(visible_header_thread_status(Some("idle")), None);
    assert_eq!(visible_header_thread_status(Some("running")), None);
    assert_eq!(visible_header_thread_status(Some("streaming")), None);
    assert_eq!(
        visible_header_thread_status(Some("Streaming response...")),
        None
    );
    assert_eq!(visible_header_thread_status(Some("thinking")), None);
    assert_eq!(visible_header_thread_status(Some("working")), None);
    assert_eq!(
        visible_header_thread_status(Some("system error")),
        Some("system error")
    );
}

#[test]
fn header_title_layout_is_left_aligned_and_larger() {
    let bar_class = header_bar_class();
    assert!(bar_class.contains("justify-between"));
    assert!(bar_class.contains("px-5"));
    assert!(!bar_class.contains("mx-auto"));
    assert!(!bar_class.contains("max-w-"));

    assert!(header_title_class().contains("text-base"));
    assert!(header_actions_trigger_class().contains("size-7"));
}

#[test]
fn header_actions_menu_opens_to_the_right() {
    let class = header_actions_menu_position_class();
    assert!(class.contains("absolute left-0 top-8"));
    assert!(!class.contains("right-0"));
}

#[test]
fn scroll_to_bottom_button_is_composer_aligned() {
    let class = scroll_to_bottom_button_class();
    assert!(class.contains("mx-auto"));
    assert!(class.contains("mb-2"));
    assert!(class.contains("flex"));
    assert!(!class.contains("hidden"));
    assert!(!class.contains("absolute"));
    assert!(!class.contains("bottom-"));
}

#[test]
fn scroll_to_bottom_button_leaves_visibility_to_the_browser_helper() {
    let source = include_str!("shell.rs");
    let start = source
        .find("id: \"scroll-to-bottom\",")
        .expect("scroll button should render");
    let end = source[start..]
        .find("aria_label")
        .expect("scroll button should set an accessible label");
    let button = &source[start..start + end];

    assert!(!button.contains("style:"), "{button}");
    assert!(!button.contains("hidden:"), "{button}");
}

#[test]
fn scroll_to_bottom_button_is_only_conditional_in_the_native_renderer() {
    if cfg!(all(feature = "native", not(target_arch = "wasm32"))) {
        assert!(!scroll_to_bottom_button_should_render(false));
        assert!(scroll_to_bottom_button_should_render(true));
    } else {
        assert!(scroll_to_bottom_button_should_render(false));
        assert!(scroll_to_bottom_button_should_render(true));
    }
}

#[test]
fn conversation_scroll_uses_full_body_with_bottom_buffer() {
    let body_class = conversation_body_class();
    assert!(body_class.contains("flex-1"));
    assert!(body_class.contains("overflow-hidden"));

    let scroll_class = conversation_scroll_class();
    assert!(scroll_class.contains("absolute inset-0"));
    assert!(scroll_class.contains("overflow-y-auto"));

    let content_class = conversation_content_class();
    assert!(content_class.contains("w-full"));
    assert!(content_class.contains("min-w-0"));
    assert!(content_class.contains("max-w-[49.5rem]"));
    assert!(content_class.contains("pb-56"));
}

#[test]
fn historical_turns_do_not_use_estimated_containment_height() {
    let class = turn_container_class();

    assert_eq!(class, "py-0.5");
    assert!(!class.contains("content-visibility"));
    assert!(!class.contains("contain-intrinsic-size"));
}

#[test]
fn work_items_are_grouped_before_the_final_response() {
    let (work, response) = split_turn_work_items(vec![
        ThreadItem::CommandExecution {
            id: "command-1".to_string(),
            command: "pwd".to_string(),
            cwd: None,
            status: "completed".to_string(),
            output: None,
            exit_code: Some(0),
            duration_ms: Some(10),
        },
        ThreadItem::AgentMessage {
            id: "agent-1".to_string(),
            text: "Done.".to_string(),
            phase: None,
        },
    ]);

    assert_eq!(work.len(), 1);
    assert_eq!(response.len(), 1);
    assert!(matches!(work[0], ThreadItem::CommandExecution { .. }));
    assert!(matches!(response[0], ThreadItem::AgentMessage { .. }));
}

#[test]
fn work_summary_uses_live_elapsed_then_exact_completed_duration() {
    assert_eq!(
        turn_work_summary_label(true, true, Some(5_000), Some(9_000)).as_deref(),
        Some("Working for 5s")
    );
    assert_eq!(
        turn_work_summary_label(true, false, None, Some(9_000)).as_deref(),
        Some("Worked for 9s")
    );
    assert_eq!(
        turn_work_summary_label(false, true, Some(5_000), None),
        None
    );
}

#[test]
fn work_summary_replaces_only_duplicate_progress_statuses() {
    assert_eq!(
        suppress_duplicate_work_status(Some("Working for 5s".to_string()), true),
        None
    );
    assert_eq!(
        suppress_duplicate_work_status(Some("Failed for 5s".to_string()), true).as_deref(),
        Some("Failed for 5s")
    );
}

#[test]
fn rendered_work_summary_precedes_the_final_message_and_collapses_when_done() {
    let html = render_turn_html_with_thread_status(
        Turn {
            user_message: Some("check".to_string()),
            user_inputs: Vec::new(),
            items: vec![
                ThreadItem::CommandExecution {
                    id: "command-1".to_string(),
                    command: "pwd".to_string(),
                    cwd: None,
                    status: "completed".to_string(),
                    output: None,
                    exit_code: Some(0),
                    duration_ms: Some(10),
                },
                ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "Done.".to_string(),
                    phase: None,
                },
            ],
            turn_id: Some("turn-1".to_string()),
            status: Some("completed".to_string()),
            work_duration_ms: Some(9_000),
            active_started_at_ms: None,
        },
        "idle",
    );

    let summary = html.find("Worked for 9s").expect("work summary");
    let final_message = html.find("Done.").expect("final message");
    assert!(summary < final_message, "{html}");
    assert!(
        html.contains("data-testid=\"turn-work-activity\""),
        "{html}"
    );
    assert!(html.contains("cursor-pointer"), "{html}");
    assert!(html.contains("Ran command"), "{html}");
    assert!(!html.contains("Ran: pwd"), "{html}");
    assert!(!html.contains("content-visibility"), "{html}");
    assert!(!html.contains("contain-intrinsic-size"), "{html}");
}

#[test]
fn composer_overlay_does_not_paint_over_conversation() {
    let overlay_class = composer_overlay_class();
    assert!(overlay_class.contains("absolute"));
    assert!(overlay_class.contains("bottom-0"));
    assert!(overlay_class.contains("bg-transparent"));
    assert!(overlay_class.contains("pointer-events-none"));

    assert!(composer_shell_class().contains("pointer-events-auto"));
    assert!(composer_shell_class().contains("max-w-[49.5rem]"));
}

#[test]
fn turn_status_line_prefers_live_status_for_last_turn() {
    assert_eq!(
        turn_status_line(true, None, Some("running"), Some(12_000), Some(12_000)).as_deref(),
        Some("Working for 12s")
    );
    assert_eq!(
        turn_status_line(
            true,
            None,
            Some("streaming response..."),
            Some(1_257_000),
            Some(1_257_000)
        )
        .as_deref(),
        Some("Working for 20m 57s")
    );
    assert_eq!(
        turn_status_line(true, None, Some("running"), None, None).as_deref(),
        Some("Working")
    );
    assert_eq!(
        turn_status_line(true, None, Some("running"), Some(999), Some(999)).as_deref(),
        Some("Working for 0s")
    );
    assert_eq!(
        turn_status_line(true, None, Some("thinking"), None, None).as_deref(),
        Some("Thinking")
    );
    assert_eq!(
        turn_status_line(true, None, Some("thinking"), None, Some(61_000)).as_deref(),
        Some("Thinking for 1m 01s")
    );
    assert_eq!(
        turn_status_line(true, None, Some("waiting on approval"), None, Some(5_000)).as_deref(),
        Some("Reviewing approval request for 5s")
    );
    assert_eq!(
        turn_status_line(true, None, Some("waiting on input"), None, None).as_deref(),
        Some("Waiting on input")
    );
}

#[test]
fn turn_status_line_tracks_live_status_transitions_without_completion() {
    assert_eq!(
        turn_status_line(true, None, Some("thinking"), None, Some(4_000)).as_deref(),
        Some("Thinking for 4s")
    );
    assert_eq!(
        turn_status_line(true, None, Some("streaming response..."), None, Some(7_000)).as_deref(),
        Some("Working for 7s")
    );
    assert_eq!(
        turn_status_line(true, None, Some("running"), None, Some(9_000)).as_deref(),
        Some("Working for 9s")
    );
}

#[test]
fn turn_status_line_shows_work_duration_after_completion() {
    assert_eq!(
        turn_status_line(true, None, Some("idle"), Some(91_000), None).as_deref(),
        Some("Worked for 1m 31s")
    );
    assert_eq!(
        turn_status_line(false, None, Some("running"), Some(5_000), Some(5_000)).as_deref(),
        None
    );
    assert_eq!(turn_status_line(true, None, Some("idle"), None, None), None);
}

#[test]
fn turn_status_line_shows_interrupted_turn_status() {
    assert_eq!(
        turn_status_line(
            false,
            Some("interrupted"),
            Some("running"),
            Some(4_500),
            None
        )
        .as_deref(),
        Some("Interrupted after 4s")
    );
    assert_eq!(
        turn_status_line(
            false,
            Some("interrupted"),
            Some("running"),
            Some(262_000),
            None
        )
        .as_deref(),
        Some("Interrupted after 4m 22s")
    );
    assert_eq!(
        turn_status_line(true, Some("aborted"), Some("running"), None, Some(12_000)).as_deref(),
        Some("Interrupted")
    );
}

#[test]
fn turn_status_line_shows_failed_turn_status() {
    assert_eq!(
        turn_status_line(false, Some("failed"), Some("idle"), Some(9_250), None).as_deref(),
        Some("Failed for 9s")
    );
    assert_eq!(
        turn_status_line(true, Some("error"), Some("running"), None, Some(12_000)).as_deref(),
        Some("Failed")
    );
}

#[test]
fn turn_status_line_clamps_negative_duration() {
    assert_eq!(
        turn_status_line(false, None, None, Some(-1_000), None),
        None
    );
    assert_eq!(turn_active_elapsed_ms(Some(10_000), 9_000), Some(0));
}

#[test]
fn composer_remains_available_after_thread_system_error() {
    assert!(!composer_is_disabled(None, None));
    assert!(composer_is_disabled(Some("thread read failed"), None));
    assert!(composer_is_disabled(None, Some("thread list failed")));
}

#[test]
fn centered_composer_is_hidden_while_url_selected_thread_loads() {
    assert!(!show_centered_composer(
        true,
        None,
        None,
        false,
        Some("019f3f38-f625-76d1-bf4d-7757f4b6549a")
    ));
    assert_eq!(
        empty_thread_message(
            true,
            Some("019f3f38-f625-76d1-bf4d-7757f4b6549a"),
            None,
            None,
            true,
        ),
        "Thread is loading."
    );
    assert!(empty_thread_is_loading(
        true,
        Some("019f3f38-f625-76d1-bf4d-7757f4b6549a"),
        None,
        None,
        true
    ));
}

#[test]
fn centered_composer_is_shown_for_new_chat() {
    assert!(show_centered_composer(
        true,
        None,
        None,
        true,
        Some("new-chat")
    ));
    assert!(show_centered_composer(
        true,
        None,
        None,
        false,
        Some("new-chat")
    ));
    assert!(!show_centered_composer(
        true,
        Some("thread read failed"),
        None,
        true,
        Some("new-chat")
    ));
}

#[test]
fn empty_selected_thread_shows_loading_instead_of_missing_data() {
    let message = empty_thread_message(true, Some("thread-123"), None, None, false);

    assert_eq!(message, "Thread is loading.");
    assert!(empty_thread_is_loading(
        true,
        Some("thread-123"),
        None,
        None,
        false
    ));
}

#[test]
fn empty_idle_thread_is_distinct_from_loading() {
    let message = empty_thread_message(true, Some("thread-123"), Some("idle"), None, false);

    assert_eq!(message, "Thread has no messages yet.");
    assert!(!empty_thread_is_loading(
        true,
        Some("thread-123"),
        Some("idle"),
        None,
        false
    ));
}

#[test]
fn loading_thread_keeps_a_header_title() {
    assert_eq!(
        thread_header_title(None, true).as_deref(),
        Some("Loading thread")
    );
    assert_eq!(
        thread_header_title(Some("Known thread".to_string()), true).as_deref(),
        Some("Known thread")
    );
}

#[test]
fn empty_visible_turns_are_labeled_without_claiming_load_failure() {
    let message = empty_thread_message(false, Some("thread-123"), Some("idle"), None, false);

    assert_eq!(message, "No visible messages yet.");
}

#[test]
fn empty_conversation_list_reports_no_conversations_yet() {
    let message = empty_thread_message(true, None, Some("idle"), None, true);

    assert_eq!(message, "No conversations yet.");
}

#[test]
fn empty_conversation_list_with_error_reports_error_loading_conversations() {
    let message = empty_thread_message(true, None, Some("idle"), Some("boom"), true);

    assert_eq!(message, "Error loading conversations.");
}

#[test]
fn selected_project_label_prefers_selected_choice_then_first_choice() {
    let choices = vec![
        SelectChoice {
            value: "/workspace/alpha".to_string(),
            label: "alpha".to_string(),
        },
        SelectChoice {
            value: "/workspace/beta".to_string(),
            label: "beta".to_string(),
        },
    ];

    assert_eq!(
        selected_project_label(Some("/workspace/beta"), &choices),
        "beta"
    );
    assert_eq!(
        selected_project_label(Some("/workspace/missing"), &choices),
        "alpha"
    );
    assert_eq!(selected_project_label(None, &[]), "Project");
}
