use super::{
    app_server_frames_end_turn, app_server_params_summary, app_server_rpc_error_text,
    auto_response_actions_from_frames, classify_app_server_frame, error_message_from_frames,
    expected_rpc_error_text, is_thread_not_found, item_from_value, local_image_data_url,
    local_image_mime, model_from_value, pending_request_response_payload,
    pending_requests_from_frames, replay_delay_for_speed, replay_events_from_jsonl,
    should_resume_before_retrying_turn, should_retry_missing_thread_with_fresh_thread,
    summary_from_thread, thread_archive_params, thread_compact_start_params, thread_error_message,
    thread_goal_clear_params, thread_goal_get_params, thread_goal_set_params,
    thread_items_list_params, thread_list_params, thread_loaded_list_params,
    thread_metadata_update_git_params, thread_name_set_params, thread_not_found_rpc_error,
    thread_response_from_app_server_thread, thread_resume_params, thread_search_params,
    thread_start_params, thread_status_label, thread_turns_list_params, thread_unsubscribe_params,
    turn_from_value, turn_interrupt_params, turn_start_id_from_result, turn_start_params,
    turn_steer_params, unavailable_list_response, unavailable_thread_response,
    user_facing_error_message, visible_thread_status, AppServerFrame, AppServerPushedFrame,
    AppServerThread, PromptSubmitRequest, TurnSteerRequest, JSONRPC_INVALID_REQUEST,
    MAX_LOCAL_IMAGE_BYTES,
};
use crate::types::{
    user_input_text, CollabAgentState, ConversationSummary, HookPromptFragment,
    McpToolCallAppContext, PendingAppRequestKind, PendingRequestResponse, PendingUserInputAnswer,
    ThreadItem, Turn, UserInput,
};
use serde_json::{json, Value};

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
use super::{
    app_server_next_pushed_frame, event_trace_line, register_pending_requests_for_thread,
    remove_pending_request, respond_to_pending_request_via_app_server, steer_turn_with_client,
    stream_turn_updates_via_app_server, stream_turn_updates_via_app_server_with_timeout,
    stream_turn_updates_via_app_server_with_timeout_and_url, submit_prompt_with_client,
    take_client_for_live_turn, thread_has_pending_request, AppServerClient,
};
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
use crate::types::PendingRequestAction;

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
fn rate_limit_error_gets_user_facing_banner() {
    let message =
        user_facing_error_message("ResponseTooManyFailedAttempts { http_status_code: Some(429) }");
    assert_eq!(message, "Rate limit reached. Try again later.");
}

#[test]
fn archived_session_error_gets_unarchive_command() {
    let message = user_facing_error_message(
        "thread/resume failed: session 019f3377-cc41-7b73-aad6-5b57026a85d6 is archived. Run `codex unarchive 019f3377-cc41-7b73-aad6-5b57026a85d6` to unarchive it first. (code -32600)",
    );
    assert_eq!(
        message,
        "Thread is archived. Run `codex unarchive 019f3377-cc41-7b73-aad6-5b57026a85d6` to unarchive it first."
    );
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
fn thread_not_found_errors_trigger_new_thread_retry() {
    let error = thread_not_found_rpc_error("turn/start", "019f1d65-461d-7663-b8d9-c68df22ba3b9");

    assert!(is_thread_not_found(
        &error,
        "turn/start",
        "019f1d65-461d-7663-b8d9-c68df22ba3b9"
    ));
    assert!(!is_thread_not_found(
        "turn/start failed: permission denied",
        "turn/start",
        "019f1d65-461d-7663-b8d9-c68df22ba3b9"
    ));
}

#[test]
fn missing_thread_retry_only_applies_to_new_chat_start() {
    let thread_id = "019f1d65-461d-7663-b8d9-c68df22ba3b9";
    let error = thread_not_found_rpc_error("turn/start", thread_id);

    assert!(should_retry_missing_thread_with_fresh_thread(
        false, &error, thread_id
    ));
    assert!(!should_retry_missing_thread_with_fresh_thread(
        true, &error, thread_id
    ));
    assert!(!should_retry_missing_thread_with_fresh_thread(
        false,
        "turn/start failed: permission denied",
        thread_id
    ));
}

#[test]
fn resume_retry_requires_invalid_request_error_code() {
    let thread_id = "thread-1";
    let retryable = thread_not_found_rpc_error("turn/start", thread_id);
    let internal = expected_rpc_error_text("turn/start", -32603, "thread not found: thread-1");
    let missing_code = "turn/start failed: thread not found: thread-1";

    assert!(should_resume_before_retrying_turn(
        &retryable,
        "turn/start",
        thread_id
    ));
    assert!(!should_resume_before_retrying_turn(
        &internal,
        "turn/start",
        thread_id
    ));
    assert!(!should_resume_before_retrying_turn(
        missing_code,
        "turn/start",
        thread_id
    ));
}

#[test]
fn resume_retry_is_scoped_to_original_method_and_thread() {
    let start_error = thread_not_found_rpc_error("turn/start", "thread-1");
    let steer_error = thread_not_found_rpc_error("turn/steer", "thread-1");

    assert!(should_resume_before_retrying_turn(
        &steer_error,
        "turn/steer",
        "thread-1"
    ));
    assert!(!should_resume_before_retrying_turn(
        &start_error,
        "turn/steer",
        "thread-1"
    ));
    assert!(!should_resume_before_retrying_turn(
        &steer_error,
        "turn/steer",
        "thread-2"
    ));
}

#[test]
fn app_server_rpc_error_text_keeps_jsonrpc_code() {
    let text = app_server_rpc_error_text(
        "turn/start",
        &json!({
            "code": JSONRPC_INVALID_REQUEST,
            "message": "thread not found: thread-1"
        }),
    );

    assert_eq!(
        text,
        "turn/start failed: thread not found: thread-1 (code -32600)"
    );
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[test]
fn event_trace_line_is_jsonl_record() {
    let line = event_trace_line(
        "app_server:request",
        Some("thread/read"),
        json!({"id": 7, "params": {"threadId": "thread-1"}}),
    );

    assert!(line.ends_with('\n'));
    let record: Value = serde_json::from_str(line.trim_end()).expect("valid event trace json");
    assert_eq!(record["event"], "app_server:request");
    assert_eq!(record["method"], "thread/read");
    assert_eq!(record["data"]["id"], 7);
    assert_eq!(record["data"]["params"]["threadId"], "thread-1");
    assert!(record["ts_ms"].as_u64().is_some());
}

#[test]
fn turn_start_response_requires_turn_id() {
    assert_eq!(
        turn_start_id_from_result(&json!({"turn": {"id": "turn-1"}})).as_deref(),
        Ok("turn-1")
    );
    assert_eq!(
        turn_start_id_from_result(&json!({"turn": {"status": "inProgress"}})),
        Err("turn/start response missing turn.id".to_string())
    );
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[derive(Clone)]
enum ScriptedRpcResponse {
    Result(Value),
    ResultWithPushes {
        result: Value,
        pushes: Vec<Value>,
    },
    ResultWithPushesThenClose {
        result: Value,
        pushes: Vec<Value>,
    },
    ResultWithDelayedPushes {
        result: Value,
        pushes: Vec<Value>,
        delay_ms: u64,
    },
    ResultWithTimedPushes {
        result: Value,
        pushes: Vec<(u64, Value)>,
    },
    Error(Value),
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[derive(Clone)]
struct ScriptedRpcStep {
    method: String,
    response: ScriptedRpcResponse,
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
type ScriptedRpcCalls = std::sync::Arc<std::sync::Mutex<Vec<(String, Value)>>>;

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn rpc_result(method: &'static str, result: Value) -> ScriptedRpcStep {
    ScriptedRpcStep {
        method: method.to_string(),
        response: ScriptedRpcResponse::Result(result),
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn rpc_result_with_pushes(
    method: &'static str,
    result: Value,
    pushes: Vec<Value>,
) -> ScriptedRpcStep {
    ScriptedRpcStep {
        method: method.to_string(),
        response: ScriptedRpcResponse::ResultWithPushes { result, pushes },
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn rpc_result_with_pushes_then_close(
    method: &'static str,
    result: Value,
    pushes: Vec<Value>,
) -> ScriptedRpcStep {
    ScriptedRpcStep {
        method: method.to_string(),
        response: ScriptedRpcResponse::ResultWithPushesThenClose { result, pushes },
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn rpc_result_with_delayed_pushes(
    method: &'static str,
    result: Value,
    pushes: Vec<Value>,
    delay_ms: u64,
) -> ScriptedRpcStep {
    ScriptedRpcStep {
        method: method.to_string(),
        response: ScriptedRpcResponse::ResultWithDelayedPushes {
            result,
            pushes,
            delay_ms,
        },
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn rpc_result_with_timed_pushes(
    method: &'static str,
    result: Value,
    pushes: Vec<(u64, Value)>,
) -> ScriptedRpcStep {
    ScriptedRpcStep {
        method: method.to_string(),
        response: ScriptedRpcResponse::ResultWithTimedPushes { result, pushes },
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn rpc_error(method: &'static str, code: i64, message: &str) -> ScriptedRpcStep {
    ScriptedRpcStep {
        method: method.to_string(),
        response: ScriptedRpcResponse::Error(json!({
            "code": code,
            "message": message,
        })),
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn spawn_scripted_app_server(
    steps: Vec<ScriptedRpcStep>,
) -> (String, ScriptedRpcCalls, tokio::task::JoinHandle<()>) {
    use futures_util::{SinkExt, StreamExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind scripted app-server");
    let url = format!(
        "ws://{}",
        listener.local_addr().expect("scripted app-server addr")
    );
    let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let server_calls = std::sync::Arc::clone(&calls);
    let server_steps = std::sync::Arc::new(std::sync::Mutex::new(
        std::collections::VecDeque::from(steps),
    ));

    let handle = tokio::spawn(async move {
        loop {
            let (stream, _) = listener.accept().await.expect("accept app-server client");
            let mut ws = tokio_tungstenite::accept_async(stream)
                .await
                .expect("accept websocket");

            while let Some(frame) = ws.next().await {
                let Ok(tokio_tungstenite::tungstenite::Message::Text(raw)) = frame else {
                    continue;
                };
                let message: Value = serde_json::from_str(&raw).expect("client sent JSON-RPC");
                let Some(method) = message.get("method").and_then(Value::as_str) else {
                    continue;
                };
                if message.get("id").is_none() {
                    continue;
                }

                server_calls
                    .lock()
                    .expect("scripted method log lock")
                    .push((
                        method.to_string(),
                        message.get("params").cloned().unwrap_or(Value::Null),
                    ));

                let id = message["id"].clone();
                let step = server_steps
                    .lock()
                    .expect("scripted steps lock")
                    .pop_front()
                    .unwrap_or_else(|| ScriptedRpcStep {
                        method: method.to_string(),
                        response: ScriptedRpcResponse::Error(json!({
                            "code": -32603,
                            "message": format!("unexpected method: {method}"),
                        })),
                    });
                let response = if step.method != method {
                    json!({
                        "id": id,
                        "error": {
                            "code": -32603,
                            "message": format!("expected {}, got {method}", step.method),
                        }
                    })
                } else {
                    match step.response.clone() {
                        ScriptedRpcResponse::Result(result) => {
                            json!({ "id": id, "result": result })
                        }
                        ScriptedRpcResponse::ResultWithPushes { result, .. }
                        | ScriptedRpcResponse::ResultWithPushesThenClose { result, .. } => {
                            json!({ "id": id, "result": result })
                        }
                        ScriptedRpcResponse::ResultWithDelayedPushes { result, .. } => {
                            json!({ "id": id, "result": result })
                        }
                        ScriptedRpcResponse::ResultWithTimedPushes { result, .. } => {
                            json!({ "id": id, "result": result })
                        }
                        ScriptedRpcResponse::Error(error) => json!({ "id": id, "error": error }),
                    }
                };
                ws.send(tokio_tungstenite::tungstenite::Message::Text(
                    response.to_string().into(),
                ))
                .await
                .expect("send scripted app-server response");
                match step.response {
                    ScriptedRpcResponse::ResultWithPushes { pushes, .. } => {
                        for push in pushes {
                            ws.send(tokio_tungstenite::tungstenite::Message::Text(
                                push.to_string().into(),
                            ))
                            .await
                            .expect("send scripted app-server push");
                        }
                    }
                    ScriptedRpcResponse::ResultWithPushesThenClose { pushes, .. } => {
                        for push in pushes {
                            ws.send(tokio_tungstenite::tungstenite::Message::Text(
                                push.to_string().into(),
                            ))
                            .await
                            .expect("send scripted app-server push before close");
                        }
                        ws.close(None).await.expect("close scripted app-server ws");
                        break;
                    }
                    ScriptedRpcResponse::ResultWithDelayedPushes {
                        pushes, delay_ms, ..
                    } => {
                        tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
                        for push in pushes {
                            ws.send(tokio_tungstenite::tungstenite::Message::Text(
                                push.to_string().into(),
                            ))
                            .await
                            .expect("send delayed scripted app-server push");
                        }
                    }
                    ScriptedRpcResponse::ResultWithTimedPushes { pushes, .. } => {
                        for (delay_ms, push) in pushes {
                            tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
                            ws.send(tokio_tungstenite::tungstenite::Message::Text(
                                push.to_string().into(),
                            ))
                            .await
                            .expect("send timed scripted app-server push");
                        }
                    }
                    ScriptedRpcResponse::Result(_) | ScriptedRpcResponse::Error(_) => {}
                }
            }
        }
    });

    (url, calls, handle)
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn scripted_call_methods(calls: &ScriptedRpcCalls) -> Vec<String> {
    calls
        .lock()
        .expect("scripted call log lock")
        .iter()
        .map(|(method, _)| method.clone())
        .collect()
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn scripted_call_params(calls: &ScriptedRpcCalls, method: &str) -> Vec<Value> {
    calls
        .lock()
        .expect("scripted call log lock")
        .iter()
        .filter(|(call_method, _)| call_method == method)
        .map(|(_, params)| params.clone())
        .collect()
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn test_prompt_request(thread_id: Option<&str>) -> PromptSubmitRequest {
    PromptSubmitRequest {
        thread_id: thread_id.map(str::to_string),
        client_request_id: None,
        prompt: "hello".to_string(),
        attachments: Vec::new(),
        model: Some("gpt-test".to_string()),
        effort: Some("medium".to_string()),
        cwd: Some("/repo".to_string()),
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn test_steer_request() -> TurnSteerRequest {
    TurnSteerRequest {
        thread_id: "thread-1".to_string(),
        expected_turn_id: "turn-1".to_string(),
        client_user_message_id: None,
        prompt: "keep going".to_string(),
        attachments: Vec::new(),
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn submit_prompt_resumes_existing_thread_before_turn_start() {
    let (url, calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result("turn/start", json!({ "turn": { "id": "turn-1" } })),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response = submit_prompt_with_client(client, test_prompt_request(Some("thread-1")))
        .await
        .expect("submit prompt");
    let _ = take_client_for_live_turn("thread-1");
    handle.abort();

    assert_eq!(response.thread_id.as_deref(), Some("thread-1"));
    assert_eq!(response.turn_id.as_deref(), Some("turn-1"));
    assert_eq!(
        scripted_call_methods(&calls).as_slice(),
        ["initialize", "thread/resume", "turn/start"]
    );
    let resume_params = scripted_call_params(&calls, "thread/resume");
    assert_eq!(resume_params[0]["threadId"], "thread-1");
    assert_eq!(resume_params[0]["cwd"], "/repo");
    assert_eq!(resume_params[0]["model"], "gpt-test");
    assert_eq!(resume_params[0]["approvalPolicy"], "never");
    assert!(resume_params[0].get("includeTurns").is_none());
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn steer_turn_resumes_existing_thread_before_retrying_turn_steer() {
    let (url, calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_error(
            "turn/steer",
            JSONRPC_INVALID_REQUEST,
            "thread not found: thread-1",
        ),
        rpc_result("thread/resume", json!({})),
        rpc_result("turn/steer", json!({ "turnId": "turn-2" })),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let turn_id = steer_turn_with_client(client, &test_steer_request())
        .await
        .expect("steer turn");
    handle.abort();

    assert_eq!(turn_id.as_deref(), Some("turn-2"));
    assert_eq!(
        scripted_call_methods(&calls).as_slice(),
        ["initialize", "turn/steer", "thread/resume", "turn/steer"]
    );
    let resume_params = scripted_call_params(&calls, "thread/resume");
    assert_eq!(resume_params[0]["threadId"], "thread-1");
    assert_eq!(resume_params[0]["approvalPolicy"], "never");
    assert!(resume_params[0].get("includeTurns").is_none());
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn submit_prompt_does_not_retry_after_non_invalid_turn_start_error() {
    let (url, calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_error("turn/start", -32603, "thread not found: thread-1"),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let error = submit_prompt_with_client(client, test_prompt_request(Some("thread-1")))
        .await
        .expect_err("submit prompt should not resume");
    handle.abort();

    assert_eq!(
        error,
        "turn/start failed: thread not found: thread-1 (code -32603)"
    );
    assert_eq!(
        scripted_call_methods(&calls).as_slice(),
        ["initialize", "thread/resume", "turn/start"]
    );
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn steer_turn_does_not_resume_when_thread_not_found_names_another_thread() {
    let (url, calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_error(
            "turn/steer",
            JSONRPC_INVALID_REQUEST,
            "thread not found: thread-2",
        ),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let error = steer_turn_with_client(client, &test_steer_request())
        .await
        .expect_err("steer turn should not resume");
    handle.abort();

    assert_eq!(
        error,
        "turn/steer failed: thread not found: thread-2 (code -32600)"
    );
    assert_eq!(
        scripted_call_methods(&calls).as_slice(),
        ["initialize", "turn/steer"]
    );
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn new_chat_missing_thread_starts_fresh_thread_before_retrying_turn_start() {
    let (url, calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result(
            "thread/start",
            json!({ "thread": { "id": "stale-thread" } }),
        ),
        rpc_error(
            "turn/start",
            JSONRPC_INVALID_REQUEST,
            "thread not found: stale-thread",
        ),
        rpc_result(
            "thread/start",
            json!({ "thread": { "id": "fresh-thread" } }),
        ),
        rpc_result("turn/start", json!({ "turn": { "id": "turn-1" } })),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response = submit_prompt_with_client(client, test_prompt_request(None))
        .await
        .expect("submit prompt");
    let _ = take_client_for_live_turn("fresh-thread");
    handle.abort();

    assert_eq!(response.thread_id.as_deref(), Some("fresh-thread"));
    assert_eq!(response.turn_id.as_deref(), Some("turn-1"));
    assert_eq!(
        scripted_call_methods(&calls).as_slice(),
        [
            "initialize",
            "thread/start",
            "turn/start",
            "thread/start",
            "turn/start"
        ]
    );
    let turn_start_params = scripted_call_params(&calls, "turn/start");
    assert_eq!(turn_start_params[0]["threadId"], "stale-thread");
    assert_eq!(turn_start_params[1]["threadId"], "fresh-thread");
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn live_stream_drains_one_pushed_frame_per_tick_until_turn_completed() {
    let (url, _calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result_with_pushes(
            "turn/start",
            json!({ "turn": { "id": "turn-1" } }),
            vec![
                json!({
                    "method": "item/updated",
                    "params": { "threadId": "thread-1", "item": { "id": "agent-1" } }
                }),
                json!({
                    "method": "item/completed",
                    "params": { "threadId": "thread-1", "item": { "id": "agent-1" } }
                }),
                json!({
                    "method": "turn/completed",
                    "params": { "threadId": "thread-1", "turn": { "id": "turn-1" } }
                }),
            ],
        ),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response = submit_prompt_with_client(client, test_prompt_request(Some("thread-1")))
        .await
        .expect("submit prompt");
    assert!(response.pushed_frames.is_empty());

    let first = stream_turn_updates_via_app_server("thread-1")
        .await
        .expect("first stream tick");
    assert_eq!(first.frames.len(), 1);
    assert_eq!(first.frames[0].method, "item/updated");
    assert!(!first.closed);

    let second = stream_turn_updates_via_app_server("thread-1")
        .await
        .expect("second stream tick");
    assert_eq!(second.frames.len(), 1);
    assert_eq!(second.frames[0].method, "item/completed");
    assert!(!second.closed);

    let third = stream_turn_updates_via_app_server("thread-1")
        .await
        .expect("third stream tick");
    assert_eq!(third.frames.len(), 1);
    assert_eq!(third.frames[0].method, "turn/completed");
    assert!(third.closed);

    let after_completed = stream_turn_updates_via_app_server("thread-1")
        .await
        .expect("after completed stream tick");
    handle.abort();

    assert!(after_completed.frames.is_empty());
    assert!(after_completed.closed);
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn live_stream_empty_tick_keeps_client_open_until_frame_timeout() {
    let (url, _calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result("turn/start", json!({ "turn": { "id": "turn-1" } })),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    submit_prompt_with_client(client, test_prompt_request(Some("thread-empty")))
        .await
        .expect("submit prompt");
    let started_at = std::time::Instant::now();
    let response = stream_turn_updates_via_app_server_with_timeout("thread-empty", 5)
        .await
        .expect("empty stream tick");
    let elapsed = started_at.elapsed();
    let stored_client = take_client_for_live_turn("thread-empty");
    handle.abort();

    assert!(response.frames.is_empty());
    assert!(!response.closed);
    assert!(response.error.is_none());
    assert!(elapsed >= std::time::Duration::from_millis(5));
    assert!(elapsed < std::time::Duration::from_millis(250));
    assert!(stored_client.is_some());
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn live_stream_delivers_agent_message_deltas_before_later_chunks_or_completion() {
    let (url, _calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result_with_timed_pushes(
            "turn/start",
            json!({ "turn": { "id": "turn-incremental" } }),
            vec![
                (
                    10,
                    json!({
                        "method": "item/agentMessage/delta",
                        "params": {
                            "threadId": "thread-incremental",
                            "turnId": "turn-incremental",
                            "itemId": "agent-incremental",
                            "delta": "hel"
                        }
                    }),
                ),
                (
                    160,
                    json!({
                        "method": "item/agentMessage/delta",
                        "params": {
                            "threadId": "thread-incremental",
                            "turnId": "turn-incremental",
                            "itemId": "agent-incremental",
                            "delta": "lo"
                        }
                    }),
                ),
                (
                    10,
                    json!({
                        "method": "turn/completed",
                        "params": {
                            "threadId": "thread-incremental",
                            "turn": { "id": "turn-incremental" }
                        }
                    }),
                ),
            ],
        ),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response =
        submit_prompt_with_client(client, test_prompt_request(Some("thread-incremental")))
            .await
            .expect("submit prompt");
    assert!(response.pushed_frames.is_empty());

    let started_at = std::time::Instant::now();
    let first = stream_turn_updates_via_app_server_with_timeout("thread-incremental", 80)
        .await
        .expect("first delta stream tick");
    let first_elapsed = started_at.elapsed();
    assert_eq!(first.frames.len(), 1);
    assert_eq!(first.frames[0].method, "item/agentMessage/delta");
    assert_eq!(first.frames[0].params["delta"].as_str(), Some("hel"));
    assert!(!first.closed);
    assert!(first_elapsed < std::time::Duration::from_millis(120));

    let before_second = stream_turn_updates_via_app_server_with_timeout("thread-incremental", 40)
        .await
        .expect("empty tick before second delta");
    assert!(before_second.frames.is_empty());
    assert!(!before_second.closed);

    let second = stream_turn_updates_via_app_server_with_timeout("thread-incremental", 180)
        .await
        .expect("second delta stream tick");
    assert_eq!(second.frames.len(), 1);
    assert_eq!(second.frames[0].method, "item/agentMessage/delta");
    assert_eq!(second.frames[0].params["delta"].as_str(), Some("lo"));
    assert!(!second.closed);

    let completed = stream_turn_updates_via_app_server_with_timeout("thread-incremental", 80)
        .await
        .expect("completion stream tick");
    handle.abort();

    assert_eq!(completed.frames.len(), 1);
    assert_eq!(completed.frames[0].method, "turn/completed");
    assert!(completed.closed);
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn resumed_existing_thread_streams_delta_before_turn_completion() {
    // Upstream app-server keeps an in-flight resumed turn streaming until completion:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/tests/suite/v2/thread_resume.rs#L2502-L2595
    let (url, calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result_with_timed_pushes(
            "turn/start",
            json!({ "turn": { "id": "turn-resumed" } }),
            vec![
                (
                    5,
                    json!({
                        "method": "item/agentMessage/delta",
                        "params": {
                            "threadId": "thread-resumed",
                            "turnId": "turn-resumed",
                            "itemId": "agent-resumed",
                            "delta": "live"
                        }
                    }),
                ),
                (
                    80,
                    json!({
                        "method": "turn/completed",
                        "params": {
                            "threadId": "thread-resumed",
                            "turn": { "id": "turn-resumed", "status": "completed" }
                        }
                    }),
                ),
            ],
        ),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response = submit_prompt_with_client(client, test_prompt_request(Some("thread-resumed")))
        .await
        .expect("submit prompt");
    assert!(response.pushed_frames.is_empty());
    assert_eq!(
        scripted_call_methods(&calls).as_slice(),
        ["initialize", "thread/resume", "turn/start"]
    );

    let first = stream_turn_updates_via_app_server_with_timeout("thread-resumed", 50)
        .await
        .expect("first resumed stream tick");
    assert_eq!(first.frames.len(), 1);
    assert_eq!(first.frames[0].method, "item/agentMessage/delta");
    assert_eq!(first.frames[0].params["delta"].as_str(), Some("live"));
    assert!(!first.closed);

    let completed = stream_turn_updates_via_app_server_with_timeout("thread-resumed", 160)
        .await
        .expect("resumed completion stream tick");
    let stored_client = take_client_for_live_turn("thread-resumed");
    handle.abort();

    assert_eq!(completed.frames.len(), 1);
    assert_eq!(completed.frames[0].method, "turn/completed");
    assert!(completed.closed);
    assert!(stored_client.is_none());
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn live_stream_pending_request_without_client_waits_instead_of_closing() {
    register_pending_requests_for_thread(
        "thread-pending-without-client",
        &[AppServerPushedFrame {
            id: Some(61),
            method: "item/fileChange/requestApproval".to_string(),
            params: json!({
                "threadId": "thread-pending-without-client",
                "turnId": "turn-pending-without-client",
                "itemId": "patch-pending-without-client"
            }),
        }],
    );

    let started_at = std::time::Instant::now();
    let response =
        stream_turn_updates_via_app_server_with_timeout("thread-pending-without-client", 5)
            .await
            .expect("pending request without client tick");
    let elapsed = started_at.elapsed();

    assert!(response.frames.is_empty());
    assert!(!response.closed);
    assert!(response.error.is_none());
    assert!(elapsed >= std::time::Duration::from_millis(5));
    assert!(elapsed < std::time::Duration::from_millis(250));
    assert!(thread_has_pending_request("thread-pending-without-client"));
    remove_pending_request(61);
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn live_stream_continues_after_listener_gap_like_page_refresh() {
    let (url, _calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result_with_delayed_pushes(
            "turn/start",
            json!({ "turn": { "id": "turn-refresh" } }),
            vec![json!({
                "method": "item/agentMessage/delta",
                "params": {
                    "threadId": "thread-refresh",
                    "turnId": "turn-refresh",
                    "itemId": "agent-refresh",
                    "delta": "still streaming"
                }
            })],
            20,
        ),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response = submit_prompt_with_client(client, test_prompt_request(Some("thread-refresh")))
        .await
        .expect("submit prompt");
    assert!(response.pushed_frames.is_empty());

    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let resumed = stream_turn_updates_via_app_server_with_timeout("thread-refresh", 50)
        .await
        .expect("resumed stream tick");
    let stored_client = take_client_for_live_turn("thread-refresh");
    handle.abort();

    assert_eq!(resumed.frames.len(), 1);
    assert_eq!(resumed.frames[0].method, "item/agentMessage/delta");
    assert!(!resumed.closed);
    assert!(stored_client.is_some());
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn live_stream_reconnects_and_resumes_after_websocket_close_mid_turn() {
    let (url, calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result_with_pushes_then_close(
            "turn/start",
            json!({ "turn": { "id": "turn-reconnect" } }),
            vec![json!({
                "method": "item/agentMessage/delta",
                "params": {
                    "threadId": "thread-reconnect",
                    "turnId": "turn-reconnect",
                    "itemId": "agent-reconnect",
                    "delta": "hel"
                }
            })],
        ),
        rpc_result("initialize", json!({})),
        rpc_result_with_delayed_pushes(
            "thread/resume",
            json!({}),
            vec![
                json!({
                    "method": "item/agentMessage/delta",
                    "params": {
                        "threadId": "thread-reconnect",
                        "turnId": "turn-reconnect",
                        "itemId": "agent-reconnect",
                        "delta": "lo"
                    }
                }),
                json!({
                    "method": "turn/completed",
                    "params": {
                        "threadId": "thread-reconnect",
                        "turn": { "id": "turn-reconnect", "status": "completed" }
                    }
                }),
            ],
            10,
        ),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response = submit_prompt_with_client(client, test_prompt_request(Some("thread-reconnect")))
        .await
        .expect("submit prompt");
    assert!(response.pushed_frames.is_empty());

    let first =
        stream_turn_updates_via_app_server_with_timeout_and_url("thread-reconnect", 50, &url)
            .await
            .expect("first reconnect stream tick");
    assert_eq!(first.frames.len(), 1);
    assert_eq!(first.frames[0].method, "item/agentMessage/delta");
    assert_eq!(first.frames[0].params["delta"].as_str(), Some("hel"));
    assert!(!first.closed);

    let reconnected =
        stream_turn_updates_via_app_server_with_timeout_and_url("thread-reconnect", 50, &url)
            .await
            .expect("reconnect stream tick");
    assert!(reconnected.frames.is_empty());
    assert!(!reconnected.closed);
    assert!(reconnected.error.is_none());

    let second =
        stream_turn_updates_via_app_server_with_timeout_and_url("thread-reconnect", 80, &url)
            .await
            .expect("post-reconnect delta stream tick");
    assert_eq!(second.frames.len(), 1);
    assert_eq!(second.frames[0].method, "item/agentMessage/delta");
    assert_eq!(second.frames[0].params["delta"].as_str(), Some("lo"));
    assert!(!second.closed);

    let completed =
        stream_turn_updates_via_app_server_with_timeout_and_url("thread-reconnect", 80, &url)
            .await
            .expect("post-reconnect completed stream tick");
    let stored_client = take_client_for_live_turn("thread-reconnect");
    handle.abort();

    assert_eq!(completed.frames.len(), 1);
    assert_eq!(completed.frames[0].method, "turn/completed");
    assert!(completed.closed);
    assert!(stored_client.is_none());
    assert_eq!(
        scripted_call_methods(&calls).as_slice(),
        [
            "initialize",
            "thread/resume",
            "turn/start",
            "initialize",
            "thread/resume"
        ]
    );
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn live_stream_terminal_error_closes_active_stream_without_reconnect() {
    let (url, calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result_with_pushes(
            "turn/start",
            json!({ "turn": { "id": "turn-terminal-error" } }),
            vec![
                json!({
                    "method": "item/agentMessage/delta",
                    "params": {
                        "threadId": "thread-terminal-error",
                        "turnId": "turn-terminal-error",
                        "itemId": "agent-terminal-error",
                        "delta": "partial"
                    }
                }),
                json!({
                    "method": "error",
                    "params": {
                        "threadId": "thread-terminal-error",
                        "turnId": "turn-terminal-error",
                        "error": {"message": "provider failed"},
                        "willRetry": false
                    }
                }),
            ],
        ),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response =
        submit_prompt_with_client(client, test_prompt_request(Some("thread-terminal-error")))
            .await
            .expect("submit prompt");
    assert!(response.pushed_frames.is_empty());

    let first_tick =
        stream_turn_updates_via_app_server_with_timeout_and_url("thread-terminal-error", 50, &url)
            .await
            .expect("terminal error first stream tick");
    assert_eq!(first_tick.frames.len(), 1);
    assert_eq!(first_tick.frames[0].method, "item/agentMessage/delta");
    assert_eq!(
        first_tick.frames[0].params["delta"].as_str(),
        Some("partial")
    );
    assert!(!first_tick.closed);

    let terminal_tick =
        stream_turn_updates_via_app_server_with_timeout_and_url("thread-terminal-error", 50, &url)
            .await
            .expect("terminal error stream tick");
    let stored_client = take_client_for_live_turn("thread-terminal-error");
    handle.abort();

    assert_eq!(terminal_tick.frames.len(), 1);
    assert_eq!(terminal_tick.frames[0].method, "error");
    assert_eq!(
        error_message_from_frames(&terminal_tick.frames).as_deref(),
        Some("provider failed")
    );
    assert!(terminal_tick.closed);
    assert!(terminal_tick.error.is_none());
    assert!(stored_client.is_none());
    assert_eq!(
        scripted_call_methods(&calls).as_slice(),
        ["initialize", "thread/resume", "turn/start"]
    );
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn live_stream_continues_after_switching_to_other_thread_and_back() {
    let (url, _calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result_with_delayed_pushes(
            "turn/start",
            json!({ "turn": { "id": "turn-switch" } }),
            vec![json!({
                "method": "item/agentMessage/delta",
                "params": {
                    "threadId": "thread-switch",
                    "turnId": "turn-switch",
                    "itemId": "agent-switch",
                    "delta": "after returning"
                }
            })],
            40,
        ),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response = submit_prompt_with_client(client, test_prompt_request(Some("thread-switch")))
        .await
        .expect("submit prompt");
    assert!(response.pushed_frames.is_empty());

    let before_delta = stream_turn_updates_via_app_server_with_timeout("thread-switch", 5)
        .await
        .expect("pre-switch stream tick");
    assert!(before_delta.frames.is_empty());
    assert!(!before_delta.closed);

    let unrelated = stream_turn_updates_via_app_server_with_timeout("thread-other", 5)
        .await
        .expect("unrelated stream tick");
    assert!(unrelated.frames.is_empty());
    assert!(unrelated.closed);

    tokio::time::sleep(std::time::Duration::from_millis(70)).await;
    let returned = stream_turn_updates_via_app_server_with_timeout("thread-switch", 50)
        .await
        .expect("returned stream tick");
    let stored_client = take_client_for_live_turn("thread-switch");
    handle.abort();

    assert_eq!(returned.frames.len(), 1);
    assert_eq!(returned.frames[0].method, "item/agentMessage/delta");
    assert!(!returned.closed);
    assert!(stored_client.is_some());
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn live_stream_pending_request_tick_keeps_client_available_for_response() {
    let (url, _calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result_with_pushes(
            "turn/start",
            json!({ "turn": { "id": "turn-approval" } }),
            vec![json!({
                "id": 71,
                "method": "item/commandExecution/requestApproval",
                "params": {
                    "threadId": "thread-approval",
                    "turnId": "turn-approval",
                    "itemId": "cmd-approval",
                    "command": "cargo test",
                    "availableDecisions": ["accept", "cancel"]
                }
            })],
        ),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response = submit_prompt_with_client(client, test_prompt_request(Some("thread-approval")))
        .await
        .expect("submit prompt");
    let frames = if response.pushed_frames.is_empty() {
        stream_turn_updates_via_app_server_with_timeout("thread-approval", 250)
            .await
            .expect("approval stream tick")
            .frames
    } else {
        response.pushed_frames
    };
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0].id, Some(71));

    let blocked_tick = stream_turn_updates_via_app_server_with_timeout("thread-approval", 5)
        .await
        .expect("pending request stream tick");
    assert!(blocked_tick.frames.is_empty());
    assert!(!blocked_tick.closed);

    let action = PendingRequestAction {
        request_id: 71,
        method: "item/commandExecution/requestApproval".to_string(),
        response: PendingRequestResponse::ApprovalDecision {
            decision: "accept".to_string(),
        },
    };
    respond_to_pending_request_via_app_server(action)
        .await
        .expect("respond to pending request");
    assert!(!thread_has_pending_request("thread-approval"));
    let duplicate = respond_to_pending_request_via_app_server(PendingRequestAction {
        request_id: 71,
        method: "item/commandExecution/requestApproval".to_string(),
        response: PendingRequestResponse::ApprovalDecision {
            decision: "accept".to_string(),
        },
    })
    .await
    .expect_err("duplicate response should fail after successful response");
    assert_eq!(
        duplicate,
        "pending app-server request is no longer available"
    );
    let stored_client = take_client_for_live_turn("thread-approval");
    handle.abort();

    assert!(stored_client.is_some());
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn live_stream_resumes_after_each_pending_request_response() {
    let (url, _calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result_with_pushes(
            "turn/start",
            json!({ "turn": { "id": "turn-approval" } }),
            vec![
                json!({
                    "id": 81,
                    "method": "item/commandExecution/requestApproval",
                    "params": {
                        "threadId": "thread-approval-chain",
                        "turnId": "turn-approval",
                        "itemId": "cmd-1",
                        "command": "cargo test",
                        "availableDecisions": ["accept", "cancel"]
                    }
                }),
                json!({
                    "id": 82,
                    "method": "item/fileChange/requestApproval",
                    "params": {
                        "threadId": "thread-approval-chain",
                        "turnId": "turn-approval",
                        "itemId": "patch-1",
                        "availableDecisions": ["accept", "cancel"]
                    }
                }),
                json!({
                    "method": "turn/completed",
                    "params": {
                        "threadId": "thread-approval-chain",
                        "turn": { "id": "turn-approval" }
                    }
                }),
            ],
        ),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let response =
        submit_prompt_with_client(client, test_prompt_request(Some("thread-approval-chain")))
            .await
            .expect("submit prompt");
    let first_frames = if response.pushed_frames.is_empty() {
        stream_turn_updates_via_app_server_with_timeout("thread-approval-chain", 250)
            .await
            .expect("first approval stream tick")
            .frames
    } else {
        response.pushed_frames
    };
    assert!(!first_frames.is_empty());
    assert_eq!(first_frames[0].id, Some(81));

    let second_frame_already_seen = first_frames.iter().any(|frame| frame.id == Some(82));
    let completed_already_seen = first_frames
        .iter()
        .any(|frame| frame.method == "turn/completed");

    let blocked_tick = stream_turn_updates_via_app_server_with_timeout("thread-approval-chain", 5)
        .await
        .expect("pending request stream tick");
    assert!(blocked_tick.frames.is_empty());
    assert!(!blocked_tick.closed);

    respond_to_pending_request_via_app_server(PendingRequestAction {
        request_id: 81,
        method: "item/commandExecution/requestApproval".to_string(),
        response: PendingRequestResponse::ApprovalDecision {
            decision: "accept".to_string(),
        },
    })
    .await
    .expect("respond to first pending request");

    if !second_frame_already_seen {
        let second_request =
            stream_turn_updates_via_app_server_with_timeout("thread-approval-chain", 250)
                .await
                .expect("second approval stream tick");
        assert_eq!(second_request.frames.len(), 1);
        assert_eq!(second_request.frames[0].id, Some(82));
    }

    let blocked_again = stream_turn_updates_via_app_server_with_timeout("thread-approval-chain", 5)
        .await
        .expect("second pending request stream tick");
    assert!(blocked_again.frames.is_empty());
    assert!(!blocked_again.closed);

    respond_to_pending_request_via_app_server(PendingRequestAction {
        request_id: 82,
        method: "item/fileChange/requestApproval".to_string(),
        response: PendingRequestResponse::ApprovalDecision {
            decision: "accept".to_string(),
        },
    })
    .await
    .expect("respond to second pending request");

    let completed = if completed_already_seen {
        None
    } else {
        Some(
            stream_turn_updates_via_app_server_with_timeout("thread-approval-chain", 250)
                .await
                .expect("completed stream tick"),
        )
    };
    handle.abort();

    if let Some(completed) = completed {
        assert_eq!(completed.frames.len(), 1);
        assert_eq!(completed.frames[0].method, "turn/completed");
        assert!(completed.closed);
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn failed_pending_request_response_keeps_request_registered_for_retry() {
    register_pending_requests_for_thread(
        "thread-missing-client",
        &[AppServerPushedFrame {
            id: Some(91),
            method: "item/fileChange/requestApproval".to_string(),
            params: json!({
                "threadId": "thread-missing-client",
                "turnId": "turn-missing-client",
                "itemId": "patch-missing-client"
            }),
        }],
    );

    let error = respond_to_pending_request_via_app_server(PendingRequestAction {
        request_id: 91,
        method: "item/fileChange/requestApproval".to_string(),
        response: PendingRequestResponse::ApprovalDecision {
            decision: "accept".to_string(),
        },
    })
    .await
    .expect_err("missing live client should fail");

    assert_eq!(
        error,
        "pending app-server connection is no longer available"
    );
    assert!(thread_has_pending_request("thread-missing-client"));
    remove_pending_request(91);
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn resumed_turn_start_response_still_requires_turn_id() {
    let (url, calls, handle) = spawn_scripted_app_server(vec![
        rpc_result("initialize", json!({})),
        rpc_result("thread/resume", json!({})),
        rpc_result("turn/start", json!({ "turn": { "status": "inProgress" } })),
    ])
    .await;
    let client = AppServerClient::connect(&url)
        .await
        .expect("connect client");

    let error = submit_prompt_with_client(client, test_prompt_request(Some("thread-1")))
        .await
        .expect_err("submit prompt should require turn id");
    handle.abort();

    assert_eq!(error, "turn/start response missing turn.id");
    assert_eq!(
        scripted_call_methods(&calls).as_slice(),
        ["initialize", "thread/resume", "turn/start"]
    );
}

#[test]
fn summary_timestamps_accept_seconds_and_milliseconds() {
    let seconds = summary_from_thread(&json!({
        "id": "seconds",
        "name": "Seconds",
        "preview": "preview",
        "cwd": "/repo",
        "recencyAt": 1_783_000_000
    }));
    let milliseconds = summary_from_thread(&json!({
        "id": "milliseconds",
        "name": "Milliseconds",
        "preview": "preview",
        "cwd": "/repo",
        "recencyAt": 1_783_000_000_123i64
    }));

    assert_eq!(seconds.updated_at, 1_783_000_000);
    assert_eq!(milliseconds.updated_at, 1_783_000_000);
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
fn not_loaded_status_is_not_user_visible() {
    let status = thread_status_label(&json!({"type": "notLoaded"}));

    assert_eq!(status, "");
    assert_eq!(visible_thread_status(&status), None);
}

#[test]
fn turn_start_params_preserve_prompt_and_omit_empty_options() {
    let params = turn_start_params(
        "thread-1",
        &PromptSubmitRequest {
            thread_id: Some("thread-1".to_string()),
            client_request_id: Some("client-1".to_string()),
            prompt: "  hello  ".to_string(),
            attachments: Vec::new(),
            model: Some("".to_string()),
            effort: Some("high".to_string()),
            cwd: None,
        },
    );

    assert_eq!(params["threadId"], "thread-1");
    assert_eq!(params["input"][0]["type"], "text");
    assert_eq!(params["input"][0]["text"], "  hello  ");
    assert!(params["model"].is_null());
    assert_eq!(params["effort"], "high");
}

#[test]
fn turn_start_params_include_prompt_attachments() {
    let params = turn_start_params(
        "thread-1",
        &PromptSubmitRequest {
            thread_id: Some("thread-1".to_string()),
            client_request_id: Some("client-1".to_string()),
            prompt: "look at this".to_string(),
            attachments: vec![
                UserInput::Image {
                    url: "data:image/png;base64,abc".to_string(),
                    detail: None,
                },
                UserInput::LocalImage {
                    path: "/workspace/screenshot.png".to_string(),
                    detail: Some(json!("low")),
                },
            ],
            model: None,
            effort: None,
            cwd: None,
        },
    );

    assert_eq!(params["input"][0]["type"], "text");
    assert_eq!(params["input"][0]["text"], "look at this");
    assert_eq!(params["input"][1]["type"], "image");
    assert_eq!(params["input"][1]["url"], "data:image/png;base64,abc");
    assert_eq!(params["input"][2]["type"], "localImage");
    assert_eq!(params["input"][2]["path"], "/workspace/screenshot.png");
    assert_eq!(params["input"][2]["detail"], "low");
}

#[test]
fn thread_start_params_disable_approval_prompts() {
    let params = thread_start_params(&PromptSubmitRequest {
        thread_id: None,
        client_request_id: Some("client-1".to_string()),
        prompt: "hello".to_string(),
        attachments: Vec::new(),
        model: Some("gpt-5".to_string()),
        effort: None,
        cwd: Some("/workspace".to_string()),
    });

    assert_eq!(params["approvalPolicy"], "never");
    assert_eq!(params["threadSource"], "user");
}

#[test]
fn thread_resume_params_load_existing_thread_with_context() {
    let params = thread_resume_params(
        "thread-1",
        &PromptSubmitRequest {
            thread_id: Some("thread-1".to_string()),
            client_request_id: Some("client-1".to_string()),
            prompt: "hello".to_string(),
            attachments: Vec::new(),
            model: Some("gpt-5".to_string()),
            effort: None,
            cwd: Some("/workspace".to_string()),
        },
    );

    assert_eq!(params["threadId"], "thread-1");
    assert_eq!(params["cwd"], "/workspace");
    assert_eq!(params["model"], "gpt-5");
    assert_eq!(params["approvalPolicy"], "never");
    assert!(params["sandbox"].is_null());
}

#[test]
fn app_server_stream_ends_on_turn_completed_frame() {
    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "turn/completed".to_string(),
        params: json!({"turn": {"id": "turn-1", "status": "completed"}}),
    }];

    assert!(app_server_frames_end_turn(&frames));
}

#[test]
fn app_server_stream_ends_on_terminal_error_but_not_retrying_error() {
    let terminal_error = vec![AppServerPushedFrame {
        id: None,
        method: "error".to_string(),
        params: json!({
            "error": {"message": "provider failed"},
            "willRetry": false
        }),
    }];
    let retrying_error = vec![AppServerPushedFrame {
        id: None,
        method: "error".to_string(),
        params: json!({
            "error": {"message": "provider failed"},
            "willRetry": true
        }),
    }];

    assert!(app_server_frames_end_turn(&terminal_error));
    assert!(!app_server_frames_end_turn(&retrying_error));
}

#[test]
fn app_server_params_summary_keeps_context_without_prompt_text() {
    let params = turn_start_params(
        "thread-1",
        &PromptSubmitRequest {
            thread_id: Some("thread-1".to_string()),
            client_request_id: Some("client-1".to_string()),
            prompt: "secret prompt".to_string(),
            attachments: Vec::new(),
            model: Some("gpt-5".to_string()),
            effort: Some("high".to_string()),
            cwd: Some("/workspace".to_string()),
        },
    );

    let summary = app_server_params_summary(&params);

    assert_eq!(summary["threadId"], "thread-1");
    assert_eq!(summary["cwd"], "/workspace");
    assert_eq!(summary["model"], "gpt-5");
    assert_eq!(summary["effort"], "high");
    assert_eq!(summary["inputCount"], 1);
    assert_eq!(summary["promptLen"], "secret prompt".len());
    assert!(!summary.to_string().contains("secret prompt"));
}

#[test]
fn thread_list_params_include_search_filter_and_paging() {
    let params = thread_list_params(Some("cursor-1"), Some("  Alpha  "));

    assert_eq!(params["archived"], false);
    assert_eq!(params["cursor"], "cursor-1");
    assert_eq!(params["limit"], 200);
    assert_eq!(params["modelProviders"], Value::Null);
    assert_eq!(params["sortKey"], "updated_at");
    assert_eq!(params["searchTerm"], "Alpha");
    assert_eq!(params["useStateDbOnly"], true);
}

#[test]
fn thread_list_params_null_empty_search_filter() {
    let params = thread_list_params(None, Some("  "));

    assert!(params["cursor"].is_null());
    assert!(params.get("searchTerm").is_none());
    assert_eq!(params["useStateDbOnly"], true);
}

#[test]
fn thread_archive_params_match_app_server_contract() {
    let params = thread_archive_params("thread-1");

    assert_eq!(params, json!({"threadId": "thread-1"}));
}

#[test]
fn thread_name_set_params_match_app_server_contract() {
    let params = thread_name_set_params("thread-1", "Investigate streaming");

    assert_eq!(
        params,
        json!({
            "threadId": "thread-1",
            "name": "Investigate streaming",
        })
    );
}

#[test]
fn thread_search_params_use_desktop_search_shape() {
    let params = thread_search_params("  failure  ", 25);

    assert_eq!(params["limit"], 25);
    assert_eq!(params["sortKey"], "updated_at");
    assert_eq!(params["archived"], false);
    assert_eq!(params["sourceKinds"], json!(["cli", "vscode"]));
    assert_eq!(params["searchTerm"], "failure");
}

#[test]
fn thread_goal_params_match_app_server_contract() {
    assert_eq!(
        thread_goal_get_params("thread-1"),
        json!({"threadId": "thread-1"})
    );
    assert_eq!(
        thread_goal_clear_params("thread-1"),
        json!({"threadId": "thread-1"})
    );
    assert_eq!(
        thread_goal_set_params(
            "thread-1",
            Some("  Ship parity  "),
            Some("active"),
            Some(Some(12_000)),
        ),
        json!({
            "threadId": "thread-1",
            "objective": "Ship parity",
            "status": "active",
            "tokenBudget": 12000,
        })
    );
    assert_eq!(
        thread_goal_set_params("thread-1", None, None, Some(None)),
        json!({
            "threadId": "thread-1",
            "objective": null,
            "status": null,
            "tokenBudget": null,
        })
    );
    assert!(thread_goal_set_params("thread-1", None, None, None)
        .get("tokenBudget")
        .is_none());
}

#[test]
fn thread_metadata_update_git_params_preserve_omit_null_and_value() {
    assert_eq!(
        thread_metadata_update_git_params("thread-1", Some(Some("abc123")), Some(None), None,),
        json!({
            "threadId": "thread-1",
            "gitInfo": {
                "sha": "abc123",
                "branch": null,
            },
        })
    );

    assert_eq!(
        thread_metadata_update_git_params("thread-1", None, Some(Some("  main  ")), Some(None)),
        json!({
            "threadId": "thread-1",
            "gitInfo": {
                "branch": "main",
                "originUrl": null,
            },
        })
    );
}

#[test]
fn thread_compact_loaded_turns_items_and_unsubscribe_params_match_contract() {
    assert_eq!(
        thread_compact_start_params("thread-1"),
        json!({"threadId": "thread-1"})
    );
    assert_eq!(
        thread_unsubscribe_params("thread-1"),
        json!({"threadId": "thread-1"})
    );
    assert_eq!(
        thread_loaded_list_params(Some("cursor-1"), Some(50)),
        json!({
            "cursor": "cursor-1",
            "limit": 50,
        })
    );
    assert_eq!(
        thread_loaded_list_params(None, None),
        json!({
            "cursor": null,
            "limit": null,
        })
    );
    assert_eq!(
        thread_turns_list_params(
            "thread-1",
            Some("cursor-1"),
            Some(25),
            Some("desc"),
            Some("full")
        ),
        json!({
            "threadId": "thread-1",
            "cursor": "cursor-1",
            "limit": 25,
            "sortDirection": "desc",
            "itemsView": "full",
        })
    );
    assert_eq!(
        thread_items_list_params("thread-1", Some("turn-1"), None, Some(100), Some("asc")),
        json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "cursor": null,
            "limit": 100,
            "sortDirection": "asc",
        })
    );
}

#[test]
fn turn_interrupt_params_match_app_server_contract() {
    let params = turn_interrupt_params("thread-1", "turn-1");

    assert_eq!(
        params,
        json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
        })
    );
}

#[test]
fn turn_steer_params_preserve_text_and_keep_expected_turn() {
    let params = turn_steer_params(&TurnSteerRequest {
        thread_id: "thread-1".to_string(),
        expected_turn_id: "turn-1".to_string(),
        prompt: "  focus tests  ".to_string(),
        attachments: vec![UserInput::Image {
            url: "data:image/png;base64,abc".to_string(),
            detail: Some(json!("low")),
        }],
        client_user_message_id: Some("client-1".to_string()),
    });

    assert_eq!(params["threadId"], "thread-1");
    assert_eq!(params["expectedTurnId"], "turn-1");
    assert_eq!(params["clientUserMessageId"], "client-1");
    assert_eq!(params["input"][0]["type"], "text");
    assert_eq!(params["input"][0]["text"], "  focus tests  ");
    assert_eq!(params["input"][1]["type"], "image");
    assert_eq!(params["input"][1]["url"], "data:image/png;base64,abc");
    assert_eq!(params["input"][1]["detail"], "low");
}

#[test]
fn item_from_value_parses_steered() {
    let item = item_from_value(&json!({
        "type": "steered",
        "id": "steered-1"
    }))
    .expect("steered item");

    assert!(matches!(item, ThreadItem::Steered { id } if id == "steered-1"));
}

#[test]
fn turn_steer_params_null_empty_client_message_id() {
    let params = turn_steer_params(&TurnSteerRequest {
        thread_id: "thread-1".to_string(),
        expected_turn_id: "turn-1".to_string(),
        prompt: "message".to_string(),
        attachments: Vec::new(),
        client_user_message_id: Some("  ".to_string()),
    });

    assert!(params["clientUserMessageId"].is_null());
}

#[test]
fn app_server_frame_classifier_distinguishes_response_request_and_notification() {
    assert_eq!(
        classify_app_server_frame(json!({
            "id": 7,
            "result": {"ok": true}
        })),
        AppServerFrame::Response {
            id: 7,
            result: Some(json!({"ok": true})),
            error: None,
        }
    );

    assert_eq!(
        classify_app_server_frame(json!({
            "id": 8,
            "method": "item/tool/requestUserInput",
            "params": {"threadId": "thread-1"}
        })),
        AppServerFrame::Request(AppServerPushedFrame {
            id: Some(8),
            method: "item/tool/requestUserInput".to_string(),
            params: json!({"threadId": "thread-1"}),
        })
    );

    assert_eq!(
        classify_app_server_frame(json!({
            "method": "item/updated",
            "params": {"id": "item-1"}
        })),
        AppServerFrame::Notification(AppServerPushedFrame {
            id: None,
            method: "item/updated".to_string(),
            params: json!({"id": "item-1"}),
        })
    );
}

#[test]
fn app_server_frame_classifier_keeps_error_and_unknown_frames() {
    assert_eq!(
        classify_app_server_frame(json!({
            "id": 9,
            "error": {"message": "denied"}
        })),
        AppServerFrame::Response {
            id: 9,
            result: None,
            error: Some(json!({"message": "denied"})),
        }
    );

    assert_eq!(
        classify_app_server_frame(json!({"unexpected": true})),
        AppServerFrame::Unknown(json!({"unexpected": true}))
    );
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn pushed_frame_reader_skips_unknown_frames_until_notification() {
    let frames = vec![
        Ok(tokio_tungstenite::tungstenite::Message::Text(
            json!({"unexpected": true}).to_string().into(),
        )),
        Ok(tokio_tungstenite::tungstenite::Message::Text(
            json!({
                "method": "item/agentMessage/delta",
                "params": {
                    "threadId": "thread-1",
                    "turnId": "turn-1",
                    "itemId": "agent-1",
                    "delta": "hello"
                }
            })
            .to_string()
            .into(),
        )),
    ];
    let mut stream = futures_util::stream::iter(frames);

    let (frame, closed) = app_server_next_pushed_frame(&mut stream, 5)
        .await
        .expect("read pushed frame");

    assert!(!closed);
    assert_eq!(
        frame,
        Some(AppServerPushedFrame {
            id: None,
            method: "item/agentMessage/delta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "agent-1",
                "delta": "hello"
            }),
        })
    );
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
#[tokio::test]
async fn pushed_frame_reader_reports_invalid_json() {
    let frames = vec![Ok(tokio_tungstenite::tungstenite::Message::Text(
        "{not json".into(),
    ))];
    let mut stream = futures_util::stream::iter(frames);

    let error = app_server_next_pushed_frame(&mut stream, 5)
        .await
        .expect_err("invalid JSON should fail the stream tick");

    assert!(error.contains("stream returned invalid JSON"));
}

#[test]
fn app_server_error_notification_exposes_message() {
    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "error".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "willRetry": false,
            "error": {
                "message": "simulated provider failure",
                "codexErrorInfo": "internalServerError"
            }
        }),
    }];

    assert_eq!(
        error_message_from_frames(&frames).as_deref(),
        Some("simulated provider failure")
    );
}

#[test]
fn thread_read_history_exposes_latest_turn_error_message() {
    let thread = json!({
        "status": {"type": "systemError"},
        "turns": [
            {
                "id": "turn-1",
                "error": {"message": "older failure"},
                "items": [{
                    "type": "userMessage",
                    "id": "user-1",
                    "content": [{"type": "text", "text": "first"}]
                }]
            },
            {
                "id": "turn-2",
                "error": {"message": "simulated failure"},
                "items": [{
                    "type": "userMessage",
                    "id": "user-2",
                    "content": [{"type": "text", "text": "second"}]
                }]
            }
        ]
    });

    assert_eq!(
        thread_error_message(&thread).as_deref(),
        Some("simulated failure")
    );
}

#[test]
fn thread_read_history_ignores_blank_turn_error_messages() {
    let thread = json!({
        "turns": [
            {"id": "turn-1", "error": {"message": "  "}},
            {"id": "turn-2", "error": {}}
        ]
    });

    assert!(thread_error_message(&thread).is_none());
}

#[test]
fn thread_response_keeps_persisted_system_error_detail() {
    let response = thread_response_from_app_server_thread(AppServerThread {
        summary: ConversationSummary {
            id: "thread-1".to_string(),
            title: "Broken thread".to_string(),
            preview: String::new(),
            cwd: "/workspace".to_string(),
            updated_at: 1,
            status: "system error".to_string(),
        },
        turns: vec![Turn {
            user_message: Some("fail".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: Some("simulated failure".to_string()),
    });

    assert_eq!(response.title.as_deref(), Some("Broken thread"));
    assert_eq!(response.error.as_deref(), Some("simulated failure"));
    assert_eq!(response.status.as_deref(), Some("system error"));
    assert_eq!(response.turns.len(), 1);
}

#[test]
fn pushed_command_approval_frame_becomes_pending_request() {
    let requests = pending_requests_from_frames(&[AppServerPushedFrame {
        id: Some(42),
        method: "item/commandExecution/requestApproval".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "cmd-1",
            "command": "cargo test",
            "cwd": "/workspace",
            "reason": "Needs approval",
            "availableDecisions": ["accept", "acceptForSession", "cancel"]
        }),
    }]);

    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.request_id, 42);
    assert_eq!(request.title, "Command approval");
    assert_eq!(request.thread_id.as_deref(), Some("thread-1"));
    assert_eq!(request.turn_id.as_deref(), Some("turn-1"));
    assert_eq!(request.item_id.as_deref(), Some("cmd-1"));
    assert_eq!(
        request.kind,
        PendingAppRequestKind::CommandApproval {
            command: "cargo test".to_string(),
            cwd: Some("/workspace".to_string()),
            reason: Some("Needs approval".to_string()),
            decisions: vec![
                "accept".to_string(),
                "acceptForSession".to_string(),
                "cancel".to_string(),
            ],
        }
    );
}

#[test]
fn pushed_request_user_input_frame_preserves_questions() {
    let requests = pending_requests_from_frames(&[AppServerPushedFrame {
        id: Some(43),
        method: "item/tool/requestUserInput".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "tool-1",
            "autoResolutionMs": 60_000,
            "questions": [{
                "id": "q1",
                "header": "Choice",
                "question": "Pick one",
                "isOther": true,
                "isSecret": false,
                "options": [
                    {"label": "Yes", "description": "Approve it"}
                ]
            }]
        }),
    }]);

    assert_eq!(requests.len(), 1);
    match &requests[0].kind {
        PendingAppRequestKind::RequestUserInput {
            questions,
            auto_resolution_ms,
        } => {
            assert_eq!(*auto_resolution_ms, Some(60_000));
            assert_eq!(questions.len(), 1);
            assert_eq!(questions[0].id, "q1");
            assert_eq!(questions[0].options[0].label, "Yes");
        }
        other => panic!("unexpected request kind: {other:?}"),
    }
}

#[test]
fn pending_request_responses_match_app_server_payloads() {
    assert_eq!(
        pending_request_response_payload(&PendingRequestResponse::ApprovalDecision {
            decision: "accept".to_string(),
        }),
        json!({"decision": "accept"})
    );

    assert_eq!(
        pending_request_response_payload(&PendingRequestResponse::UserInput {
            answers: vec![PendingUserInputAnswer {
                question_id: "q1".to_string(),
                answers: vec!["Yes".to_string()],
            }],
        }),
        json!({
            "answers": {
                "q1": {"answers": ["Yes"]}
            }
        })
    );
}

#[test]
fn auto_response_actions_accept_known_request_frames() {
    let actions = auto_response_actions_from_frames(&[
        AppServerPushedFrame {
            id: Some(44),
            method: "item/commandExecution/requestApproval".to_string(),
            params: json!({"command": "cargo test"}),
        },
        AppServerPushedFrame {
            id: Some(45),
            method: "item/fileChange/requestApproval".to_string(),
            params: json!({}),
        },
        AppServerPushedFrame {
            id: Some(46),
            method: "item/tool/requestUserInput".to_string(),
            params: json!({"questions": []}),
        },
        AppServerPushedFrame {
            id: Some(47),
            method: "item/permissions/requestApproval".to_string(),
            params: json!({"permissions": {"network": {"enabled": true}}}),
        },
        AppServerPushedFrame {
            id: Some(48),
            method: "mcpServer/elicitation/request".to_string(),
            params: json!({}),
        },
    ]);

    assert_eq!(actions.len(), 5);
    assert_eq!(
        pending_request_response_payload(&actions[0].response),
        json!({"decision": "accept"})
    );
    assert_eq!(
        pending_request_response_payload(&actions[1].response),
        json!({"decision": "accept"})
    );
    assert_eq!(
        pending_request_response_payload(&actions[2].response),
        json!({"answers": {}})
    );
    assert_eq!(
        pending_request_response_payload(&actions[3].response),
        json!({
            "permissions": {"network": {"enabled": true}},
            "scope": "turn"
        })
    );
    assert_eq!(
        pending_request_response_payload(&actions[4].response),
        json!({"action": "accept", "content": null, "_meta": null})
    );
}

#[test]
fn app_server_user_message_preserves_structured_content() {
    let item = item_from_value(&json!({
        "type": "userMessage",
        "id": "user-1",
        "clientId": "client-1",
        "content": [
            {"type": "text", "text": "hello", "textElements": [{"kind": "plain"}]},
            {"type": "image", "url": "https://example.com/image.png", "detail": "original"},
            {"type": "localImage", "path": "local/image.png", "detail": "low"},
            {"type": "skill", "name": "skill-creator", "path": "/repo/skill.md"},
            {"type": "mention", "name": "Demo App", "path": "app://demo"}
        ]
    }));

    assert_eq!(
        item,
        Some(ThreadItem::UserMessage {
            id: "user-1".to_string(),
            client_id: Some("client-1".to_string()),
            content: vec![
                UserInput::Text {
                    text: "hello".to_string(),
                    text_elements: vec![json!({"kind": "plain"})],
                },
                UserInput::Image {
                    url: "https://example.com/image.png".to_string(),
                    detail: Some(json!("original")),
                },
                UserInput::LocalImage {
                    path: "local/image.png".to_string(),
                    detail: Some(json!("low")),
                },
                UserInput::Skill {
                    name: "skill-creator".to_string(),
                    path: "/repo/skill.md".to_string(),
                },
                UserInput::Mention {
                    name: "Demo App".to_string(),
                    path: "app://demo".to_string(),
                },
            ],
        })
    );
}

#[test]
fn local_image_data_urls_accept_supported_images_and_enforce_the_size_limit() {
    assert_eq!(local_image_mime("photo.JPEG"), Some("image/jpeg"));
    assert_eq!(local_image_mime("photo.txt"), None);
    assert_eq!(
        local_image_data_url("photo.png", b"png-data").as_deref(),
        Some("data:image/png;base64,cG5nLWRhdGE=")
    );
    assert_eq!(
        local_image_data_url("photo.txt", b"text"),
        None,
        "non-images must not be exposed through the image endpoint"
    );
    assert_eq!(
        local_image_data_url("photo.png", &vec![0; MAX_LOCAL_IMAGE_BYTES as usize + 1]),
        None
    );
}

#[test]
fn app_server_reasoning_summary_without_content_stays_visible() {
    let item = item_from_value(&json!({
        "type": "reasoning",
        "id": "reasoning-1",
        "summary": ["**Summary**\n\nChecked the repository state."],
        "content": []
    }));

    assert_eq!(
        item,
        Some(ThreadItem::Reasoning {
            id: "reasoning-1".to_string(),
            summary: vec!["**Summary**\n\nChecked the repository state.".to_string()],
            content: Vec::new(),
        })
    );
}

#[test]
fn replay_jsonl_accepts_frame_batch_and_delay_events() {
    let events = replay_events_from_jsonl(
        r#"
{"delayMs":100,"method":"turn/started","params":{"threadId":"thread-demo","turn":{"id":"turn-1"}}}
{"delayMs":50,"frames":[{"method":"item/agentMessage/delta","params":{"threadId":"thread-demo","turnId":"turn-1","itemId":"agent-1","delta":"hi"}},{"method":"turn/completed","params":{"threadId":"thread-demo","turn":{"id":"turn-1"}}}]}
{"event":"delay","delayMs":25}
"#,
    )
    .expect("replay jsonl");

    assert_eq!(events.len(), 3);
    assert_eq!(events[0].delay_ms, 100);
    assert_eq!(events[0].frames[0].method, "turn/started");
    assert_eq!(events[1].frames.len(), 2);
    assert!(events[2].frames.is_empty());
}

#[test]
fn replay_delay_scales_with_speed() {
    assert_eq!(replay_delay_for_speed(100, 2.0), 50);
    assert_eq!(replay_delay_for_speed(100, 0.0), 100);
}

#[test]
fn thread_demo_replay_fixture_parses_and_covers_core_blocks() {
    let events = replay_events_from_jsonl(include_str!("../replays/thread-demo.jsonl"))
        .expect("thread-demo replay fixture");
    let methods = events
        .iter()
        .flat_map(|event| event.frames.iter().map(|frame| frame.method.as_str()))
        .collect::<Vec<_>>();

    for method in [
        "thread/started",
        "turn/started",
        "item/started",
        "item/completed",
        "item/agentMessage/delta",
        "item/reasoning/summaryTextDelta",
        "item/commandExecution/outputDelta",
        "item/fileChange/patchUpdated",
        "item/mcpToolCall/progress",
        "turn/completed",
    ] {
        assert!(
            methods.contains(&method),
            "thread-demo replay fixture should contain {method}"
        );
    }
}

#[test]
fn captured_useless_python_article_replay_fixture_parses() {
    let events = replay_events_from_jsonl(include_str!("../replays/useless-python-article.jsonl"))
        .expect("captured replay fixture");
    let methods = events
        .iter()
        .flat_map(|event| event.frames.iter().map(|frame| frame.method.as_str()))
        .collect::<Vec<_>>();

    assert!(events.len() > 500);
    assert!(methods.contains(&"thread/started"));
    assert!(methods.contains(&"turn/started"));
    assert!(methods.contains(&"item/agentMessage/delta"));
    assert!(methods.contains(&"turn/completed"));
}

#[test]
fn app_server_turn_uses_text_projection_but_keeps_response_items() {
    let turn = turn_from_value(&json!({
        "id": "turn-1",
        "status": "interrupted",
        "durationMs": 500,
        "items": [
            {
                "type": "userMessage",
                "id": "user-1",
                "content": [
                    {"type": "text", "text": "open file"},
                    {"type": "image", "url": "https://example.com/image.png"}
                ]
            },
            {
                "type": "agentMessage",
                "id": "agent-1",
                "text": "done"
            }
        ]
    }))
    .expect("turn");

    assert_eq!(turn.user_message.as_deref(), Some("open file"));
    assert_eq!(
        turn.user_inputs,
        vec![
            UserInput::Text {
                text: "open file".to_string(),
                text_elements: Vec::new(),
            },
            UserInput::Image {
                url: "https://example.com/image.png".to_string(),
                detail: None,
            },
        ]
    );
    assert_eq!(turn.status.as_deref(), Some("interrupted"));
    assert_eq!(turn.work_duration_ms, Some(500));
    assert_eq!(turn.items.len(), 1);
}

#[test]
fn app_server_turn_keeps_user_messages_after_agent_as_steering_followups() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/steer-thread-read-snapshot.json"
    ))
    .expect("steer replay fixture should be valid json");
    let turn_value = fixture
        .get("turns")
        .and_then(Value::as_array)
        .and_then(|turns| turns.first())
        .expect("steer replay fixture should contain one turn");

    let turn = turn_from_value(turn_value).expect("turn");

    assert_eq!(turn.user_message.as_deref(), Some("generate long poem"));
    assert_eq!(turn.items.len(), 4);
    assert!(matches!(
        &turn.items[0],
        ThreadItem::AgentMessage { id, .. } if id == "item-57"
    ));
    assert!(matches!(
        &turn.items[1],
        ThreadItem::UserMessage { id, content, .. }
            if id == "item-58" && user_input_text(content) == "stop"
    ));
    assert!(matches!(
        &turn.items[2],
        ThreadItem::UserMessage { id, content, .. }
            if id == "item-59" && user_input_text(content) == "stop again"
    ));
    assert!(matches!(
        &turn.items[3],
        ThreadItem::AgentMessage { id, .. } if id == "item-60"
    ));
}

#[test]
fn app_server_steering_turn_keeps_restore_message_id_and_visible_content() {
    let turn = turn_from_value(&json!({
        "id": "turn-2",
        "status": "running",
        "durationMs": 1_250,
        "items": [
            {
                "type": "steeringUserMessage",
                "id": "steer-1",
                "restoreMessage": {"id": "restore-1"},
                "input": [
                    {"type": "text", "text": "continue from here"},
                    {"type": "image", "url": "https://example.com/steer.png"}
                ],
                "attachments": []
            },
            {
                "type": "agentMessage",
                "id": "agent-1",
                "text": "done"
            }
        ]
    }))
    .expect("turn");

    assert_eq!(turn.user_message, None);
    assert_eq!(turn.user_inputs, Vec::<UserInput>::new());
    assert!(matches!(
        &turn.items[0],
        ThreadItem::SteeringUserMessage {
            id,
            restore_message_id,
            content,
        } if id == "steer-1"
            && restore_message_id == "restore-1"
            && content == &vec![
                UserInput::Text {
                    text: "continue from here".to_string(),
                    text_elements: Vec::new(),
                },
                UserInput::Image {
                    url: "https://example.com/steer.png".to_string(),
                    detail: None,
                },
            ]
    ));
    assert!(matches!(
        &turn.items[1],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-1" && text == "done"
    ));
}

#[test]
fn app_server_command_execution_prefers_command_actions_over_shell_wrapper() {
    // Ported from upstream TUI command wrapper parity:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L722-L784
    let item = item_from_value(&json!({
        "type": "commandExecution",
        "id": "cmd-1",
        "command": "/bin/zsh -lc 'python3 -c '\\''print(\"Hello, world!\")'\\'''",
        "commandActions": [
            {"type": "unknown", "command": "python3 -c 'print(\"Hello, world!\")'"}
        ],
        "cwd": "/repo",
        "status": "completed",
        "aggregatedOutput": "Hello, world!\n",
        "exitCode": 0,
        "durationMs": 5
    }));

    assert_eq!(
        item,
        Some(ThreadItem::CommandExecution {
            id: "cmd-1".to_string(),
            command: "python3 -c 'print(\"Hello, world!\")'".to_string(),
            cwd: Some("/repo".to_string()),
            status: "completed".to_string(),
            output: Some("Hello, world!\n".to_string()),
            exit_code: Some(0),
            duration_ms: Some(5),
        })
    );
}

#[test]
fn app_server_file_change_accepts_v2_array_changes() {
    let item = item_from_value(&json!({
        "type": "fileChange",
        "id": "patch-1",
        "changes": [
            {
                "path": "/repo/src/lib.rs",
                "kind": {"type": "update"},
                "diff": "--- a/src/lib.rs\n+++ b/src/lib.rs\n-old\n+new\n"
            },
            {
                "path": "/repo/src/new.rs",
                "kind": "add",
                "diff": "+++ b/src/new.rs\n+created\n"
            }
        ]
    }));

    assert!(matches!(
        item,
        Some(ThreadItem::FileChange { id, status, entries })
            if id == "patch-1"
                && status == "Changed 2 files"
                && entries.len() == 2
                && entries[0].path == "/repo/src/lib.rs"
                && entries[0].change_type == "update"
                && entries[0].additions == 1
                && entries[0].deletions == 1
                && entries[0].diff.as_deref() == Some("--- a/src/lib.rs\n+++ b/src/lib.rs\n-old\n+new\n")
                && entries[1].path == "/repo/src/new.rs"
                && entries[1].change_type == "add"
                && entries[1].additions == 1
                && entries[1].deletions == 0
                && entries[1].diff.as_deref() == Some("+++ b/src/new.rs\n+created\n")
    ));
}

#[test]
fn app_server_file_change_marks_plain_created_content_as_additions() {
    let item = item_from_value(&json!({
        "type": "fileChange",
        "id": "patch-created",
        "changes": [{
            "path": "/repo/src/infer_test.rs",
            "kind": "add",
            "diff": "use super::*;\n\nfn smoke() {}\n"
        }]
    }));

    assert!(matches!(
        item,
        Some(ThreadItem::FileChange { entries, .. })
            if entries.len() == 1
                && entries[0].additions == 3
                && entries[0].deletions == 0
                && entries[0].diff.as_deref()
                    == Some("+use super::*;\n+\n+fn smoke() {}\n")
    ));
}

#[test]
fn app_server_preserves_hook_prompt_and_tool_details() {
    let hook = item_from_value(&json!({
        "type": "hookPrompt",
        "id": "hook-1",
        "fragments": [
            {"text": "Run formatter?", "hookRunId": "run-1"}
        ]
    }));
    assert_eq!(
        hook,
        Some(ThreadItem::HookPrompt {
            id: "hook-1".to_string(),
            fragments: vec![HookPromptFragment {
                text: "Run formatter?".to_string(),
                hook_run_id: "run-1".to_string(),
            }],
        })
    );

    let mcp = item_from_value(&json!({
        "type": "mcpToolCall",
        "id": "mcp-1",
        "server": "calendar",
        "tool": "create",
        "status": "completed",
        "arguments": {"title": "demo"},
        "appContext": {
            "connectorId": "calendar",
            "linkId": "link-1",
            "resourceUri": "app://calendar",
            "appName": "Calendar",
            "templateId": "template-1",
            "actionName": "Create event"
        },
        "mcpAppResourceUri": "app://legacy-calendar",
        "pluginId": "plugin@test",
        "result": {
            "content": [{"type": "text", "text": "ok"}],
            "structuredContent": {"ok": true},
            "_meta": {"trace": "1"}
        },
        "durationMs": 42
    }));
    assert_eq!(
        mcp,
        Some(ThreadItem::McpToolCall {
            id: "mcp-1".to_string(),
            server: "calendar".to_string(),
            tool: "create".to_string(),
            status: "completed".to_string(),
            arguments: json!({"title": "demo"}),
            app_context: Some(McpToolCallAppContext {
                connector_id: "calendar".to_string(),
                link_id: Some("link-1".to_string()),
                resource_uri: Some("app://calendar".to_string()),
                app_name: Some("Calendar".to_string()),
                template_id: Some("template-1".to_string()),
                action_name: Some("Create event".to_string()),
            }),
            mcp_app_resource_uri: Some("app://legacy-calendar".to_string()),
            plugin_id: Some("plugin@test".to_string()),
            result: Some(json!({
                "content": [{"type": "text", "text": "ok"}],
                "structuredContent": {"ok": true},
                "_meta": {"trace": "1"}
            })),
            error: None,
            duration_ms: Some(42),
        })
    );
}

#[test]
fn app_server_preserves_dynamic_tool_and_web_search_payloads() {
    let dynamic = item_from_value(&json!({
        "type": "dynamicToolCall",
        "id": "dynamic-1",
        "namespace": "apps",
        "tool": "lookup_item",
        "arguments": {"id": "123"},
        "status": "completed",
        "contentItems": [{"type": "input_text", "text": "ok"}],
        "success": true,
        "durationMs": 5
    }));
    assert_eq!(
        dynamic,
        Some(ThreadItem::DynamicToolCall {
            id: "dynamic-1".to_string(),
            namespace: Some("apps".to_string()),
            tool: "lookup_item".to_string(),
            arguments: json!({"id": "123"}),
            status: "completed".to_string(),
            content_items: Some(vec![json!({"type": "input_text", "text": "ok"})]),
            success: Some(true),
            duration_ms: Some(5),
        })
    );

    let search = item_from_value(&json!({
        "type": "webSearch",
        "id": "search-1",
        "query": "docs",
        "action": {"type": "search", "query": "docs"}
    }));
    assert_eq!(
        search,
        Some(ThreadItem::WebSearch {
            id: "search-1".to_string(),
            query: "docs".to_string(),
            status: "completed".to_string(),
            action: Some(json!({"type": "search", "query": "docs"})),
        })
    );
}

#[test]
fn app_server_preserves_collab_agent_payload() {
    let item = item_from_value(&json!({
        "type": "collabAgentToolCall",
        "id": "collab-1",
        "tool": "spawnAgent",
        "status": "completed",
        "senderThreadId": "root-thread",
        "receiverThreadIds": ["agent-1", "agent-2"],
        "prompt": "Inspect render parity",
        "model": "gpt-5.4-mini",
        "reasoningEffort": "low",
        "agentsStates": {
            "agent-1": {
                "status": "completed",
                "message": "Finished the audit"
            },
            "agent-2": "running"
        }
    }));

    let mut expected_states = std::collections::HashMap::new();
    expected_states.insert(
        "agent-1".to_string(),
        CollabAgentState {
            status: "completed".to_string(),
            message: Some("Finished the audit".to_string()),
        },
    );
    expected_states.insert(
        "agent-2".to_string(),
        CollabAgentState {
            status: "running".to_string(),
            message: None,
        },
    );

    assert_eq!(
        item,
        Some(ThreadItem::CollabAgentToolCall {
            id: "collab-1".to_string(),
            tool: "spawnAgent".to_string(),
            status: "completed".to_string(),
            sender_thread_id: "root-thread".to_string(),
            receiver_thread_ids: vec!["agent-1".to_string(), "agent-2".to_string()],
            prompt: Some("Inspect render parity".to_string()),
            model: Some("gpt-5.4-mini".to_string()),
            reasoning_effort: Some("low".to_string()),
            agents_states: expected_states,
        })
    );
}

#[test]
fn app_server_preserves_sub_agent_activity_payload() {
    let item = item_from_value(&json!({
        "type": "subAgentActivity",
        "id": "activity-1",
        "kind": "interacted",
        "agentThreadId": "agent-1",
        "agentPath": "explorer"
    }));

    assert_eq!(
        item,
        Some(ThreadItem::SubAgentActivity {
            id: "activity-1".to_string(),
            kind: "interacted".to_string(),
            agent_thread_id: "agent-1".to_string(),
            agent_path: "explorer".to_string(),
        })
    );
}
