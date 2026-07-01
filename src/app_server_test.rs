use super::{unavailable_list_response, unavailable_thread_response, user_facing_error_message};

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
    assert_eq!(
        response.error.as_deref(),
        Some("App-server unavailable. Showing fixture fallback.")
    );
}
