use super::{
    composer_is_disabled, empty_thread_is_loading, empty_thread_message, notice_class,
    pending_request_has_fallback_action, selected_project_label, status_dot_class,
    stop_turn_action, turn_active_elapsed_ms, turn_navigation_key, turn_status_line,
    visible_header_thread_status, AppNoticeTone,
};
use crate::components::composer::SelectChoice;
use crate::types::{PendingAppRequest, PendingAppRequestKind, Turn};
use serde_json::json;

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
