use super::{
    model_from_value, thread_status_label, turn_start_params, unavailable_list_response,
    unavailable_thread_response, user_facing_error_message, PromptSubmitRequest,
};
use serde_json::json;

#[test]
fn transport_failure_gets_offline_banner() {
    let message =
        user_facing_error_message("error running server function: WebSocket open failed: IO error: Connection refused (os error 111) (details: None)");
    assert_eq!(message, "App-server unavailable. Showing fixture fallback.");
}

#[test]
fn unrelated_error_is_left_as_is() {
    let message = user_facing_error_message("thread/read returned no thread");
    assert_eq!(message, "thread/read returned no thread");
}

#[test]
fn unavailable_list_response_is_empty_and_labeled() {
    let response = unavailable_list_response(
        "error running server function: WebSocket connection failed: Connection closed",
    );
    assert!(response.conversations.is_empty());
    assert_eq!(
        response.error.as_deref(),
        Some("App-server unavailable. Showing fixture fallback.")
    );
}

#[test]
fn unavailable_thread_response_is_empty_and_labeled() {
    let response = unavailable_thread_response(
        "error running server function: WebSocket open failed: IO error: Connection refused (os error 111)",
    );
    assert!(response.title.is_none());
    assert!(response.turns.is_empty());
    assert!(response.status.is_none());
    assert!(response.cwd.is_none());
    assert_eq!(
        response.error.as_deref(),
        Some("App-server unavailable. Showing fixture fallback.")
    );
}

#[test]
fn model_from_value_keeps_display_and_efforts() {
    let model = model_from_value(&json!({
        "id": "gpt-5.5-high",
        "model": "gpt-5.5",
        "displayName": "5.5",
        "isDefault": true,
        "defaultReasoningEffort": "high",
        "supportedReasoningEfforts": [
            {"reasoningEffort": "low"},
            {"reasoningEffort": "high"}
        ]
    }));

    assert_eq!(model.model, "gpt-5.5");
    assert_eq!(model.display_name, "5.5");
    assert!(model.is_default);
    assert_eq!(model.default_reasoning_effort.as_deref(), Some("high"));
    assert_eq!(model.supported_reasoning_efforts, ["low", "high"]);
}

#[test]
fn thread_status_object_becomes_user_label() {
    assert_eq!(
        thread_status_label(&json!({"type": "active", "activeFlags": []})),
        "running"
    );
    assert_eq!(
        thread_status_label(&json!({
            "type": "active",
            "activeFlags": ["waitingOnApproval"]
        })),
        "waiting on approval"
    );
    assert_eq!(thread_status_label(&json!({"type": "idle"})), "idle");
}

#[test]
fn turn_start_params_trim_prompt_and_omit_empty_options() {
    let params = turn_start_params(
        "thread-1",
        &PromptSubmitRequest {
            thread_id: Some("thread-1".to_string()),
            prompt: "  hello  ".to_string(),
            model: Some("".to_string()),
            effort: Some("high".to_string()),
            cwd: None,
        },
    );

    assert_eq!(params["threadId"], "thread-1");
    assert_eq!(params["input"][0]["type"], "text");
    assert_eq!(params["input"][0]["text"], "hello");
    assert!(params["model"].is_null());
    assert_eq!(params["effort"], "high");
}
