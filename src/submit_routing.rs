use crate::app_server;
use crate::components::shell::StopTurnAction;
use crate::types::UserInput;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActiveFollowUpMode {
    #[allow(dead_code)]
    Queue,
    SteerNow,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct QueuedFollowUp {
    pub thread_id: String,
    pub expected_turn_id: String,
    pub prompt: String,
    pub attachments: Vec<UserInput>,
    pub client_user_message_id: Option<String>,
}

#[derive(Debug)]
pub(crate) enum ActiveSubmissionRoute {
    #[allow(dead_code)]
    Queue(QueuedFollowUp),
    Steer(app_server::TurnSteerRequest),
}

pub(crate) fn active_submission_route(
    active_turn: Option<&StopTurnAction>,
    new_chat_active: bool,
    prompt: &str,
    attachments: &[UserInput],
    client_user_message_id: Option<String>,
    mode: ActiveFollowUpMode,
) -> Option<ActiveSubmissionRoute> {
    if new_chat_active || !has_submission_payload(prompt, attachments) {
        return None;
    }
    let active_turn = active_turn?;
    match mode {
        ActiveFollowUpMode::Queue => Some(ActiveSubmissionRoute::Queue(QueuedFollowUp {
            thread_id: active_turn.thread_id.clone(),
            expected_turn_id: active_turn.turn_id.clone(),
            prompt: prompt.to_string(),
            attachments: attachments.to_vec(),
            client_user_message_id,
        })),
        ActiveFollowUpMode::SteerNow => {
            Some(ActiveSubmissionRoute::Steer(app_server::TurnSteerRequest {
                thread_id: active_turn.thread_id.clone(),
                expected_turn_id: active_turn.turn_id.clone(),
                prompt: prompt.to_string(),
                attachments: attachments.to_vec(),
                client_user_message_id,
            }))
        }
    }
}

fn has_submission_payload(prompt: &str, attachments: &[UserInput]) -> bool {
    !prompt.trim().is_empty() || !attachments.is_empty()
}

#[cfg(test)]
#[path = "submit_routing_test.rs"]
mod submit_routing_test;
