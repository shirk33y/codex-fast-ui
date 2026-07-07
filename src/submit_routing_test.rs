use super::{active_submission_route, ActiveFollowUpMode, ActiveSubmissionRoute, QueuedFollowUp};
use crate::components::shell::StopTurnAction;
use crate::types::UserInput;

fn active_turn() -> StopTurnAction {
    StopTurnAction {
        thread_id: "thread-1".to_string(),
        turn_id: "turn-1".to_string(),
    }
}

#[test]
fn active_submission_can_queue_follow_up_for_current_turn() {
    let attachment = UserInput::Image {
        url: "data:image/png;base64,abc".to_string(),
        detail: None,
    };

    let route = active_submission_route(
        Some(&active_turn()),
        false,
        "next prompt",
        std::slice::from_ref(&attachment),
        Some("client-message-1".to_string()),
        ActiveFollowUpMode::Queue,
    );

    match route {
        Some(ActiveSubmissionRoute::Queue(QueuedFollowUp {
            thread_id,
            expected_turn_id,
            prompt,
            attachments,
            client_user_message_id,
        })) => {
            assert_eq!(thread_id, "thread-1");
            assert_eq!(expected_turn_id, "turn-1");
            assert_eq!(prompt, "next prompt");
            assert_eq!(attachments, vec![attachment]);
            assert_eq!(client_user_message_id.as_deref(), Some("client-message-1"));
        }
        other => panic!("expected queued follow-up route, got {other:?}"),
    }
}

#[test]
fn active_submission_can_steer_current_turn_now() {
    let route = active_submission_route(
        Some(&active_turn()),
        false,
        "adjust course",
        &[],
        Some("client-message-2".to_string()),
        ActiveFollowUpMode::SteerNow,
    );

    match route {
        Some(ActiveSubmissionRoute::Steer(request)) => {
            assert_eq!(request.thread_id, "thread-1");
            assert_eq!(request.expected_turn_id, "turn-1");
            assert_eq!(request.prompt, "adjust course");
            assert!(request.attachments.is_empty());
            assert_eq!(
                request.client_user_message_id.as_deref(),
                Some("client-message-2")
            );
        }
        other => panic!("expected steer route, got {other:?}"),
    }
}

#[test]
fn active_submission_route_ignores_new_chat_and_empty_payloads() {
    assert!(active_submission_route(
        Some(&active_turn()),
        true,
        "new chat prompt",
        &[],
        None,
        ActiveFollowUpMode::Queue,
    )
    .is_none());
    assert!(active_submission_route(
        Some(&active_turn()),
        false,
        "  ",
        &[],
        None,
        ActiveFollowUpMode::Queue,
    )
    .is_none());
    assert!(active_submission_route(
        None,
        false,
        "follow up",
        &[],
        None,
        ActiveFollowUpMode::Queue,
    )
    .is_none());
}
