#![cfg_attr(
    not(all(feature = "server", not(target_arch = "wasm32"))),
    allow(dead_code)
)]

use crate::types::{
    user_input_text, CollabAgentState, ConversationSummary, FileChangeEntry, HookPromptFragment,
    McpToolCallAppContext, ModelSummary, PendingAppRequest, PendingAppRequestKind,
    PendingRequestAction, PendingRequestOption, PendingRequestQuestion, PendingRequestResponse,
    ThreadItem, Turn, UserInput,
};
use base64::Engine;
use dioxus::fullstack::ServerEvents;
use dioxus::prelude::*;
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
use std::collections::HashMap;
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
use std::path::Path;
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
use std::sync::{Mutex, OnceLock};
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
const LIVE_STREAM_MAX_FRAMES_PER_TICK: usize = 1;
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
const LIVE_STREAM_FRAME_TIMEOUT_MS: u64 = 120;
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
const LIVE_STREAM_EVENT_FRAME_TIMEOUT_MS: u64 = 120;

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
const EVENT_TRACE_ENV: &str = "CODEX_FAST_UI_EVENT_TRACE";

const MAX_LOCAL_IMAGE_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppServerThread {
    pub summary: ConversationSummary,
    pub turns: Vec<Turn>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppServerListResponse {
    pub conversations: Vec<ConversationSummary>,
    pub error: Option<String>,
}

#[cfg_attr(not(feature = "server"), allow(dead_code))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppServerActionResponse {
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppServerThreadResponse {
    pub title: Option<String>,
    pub turns: Vec<Turn>,
    pub error: Option<String>,
    pub status: Option<String>,
    pub cwd: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppServerModelListResponse {
    pub models: Vec<ModelSummary>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptSubmitRequest {
    pub thread_id: Option<String>,
    #[serde(default)]
    pub client_request_id: Option<String>,
    pub prompt: String,
    #[serde(default)]
    pub attachments: Vec<UserInput>,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub cwd: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptSubmitResponse {
    pub thread_id: Option<String>,
    pub turn_id: Option<String>,
    pub pushed_frames: Vec<AppServerPushedFrame>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppServerStreamResponse {
    pub frames: Vec<AppServerPushedFrame>,
    pub closed: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingRequestResponseResult {
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnSteerRequest {
    pub thread_id: String,
    pub expected_turn_id: String,
    pub prompt: String,
    #[serde(default)]
    pub attachments: Vec<UserInput>,
    pub client_user_message_id: Option<String>,
}

#[cfg_attr(not(feature = "server"), allow(dead_code))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnSteerResponse {
    pub turn_id: Option<String>,
    pub pushed_frames: Vec<AppServerPushedFrame>,
    pub error: Option<String>,
}

#[cfg_attr(not(feature = "server"), allow(dead_code))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadSearchMatch {
    pub thread: ConversationSummary,
    pub snippet: Option<String>,
}

#[cfg_attr(not(feature = "server"), allow(dead_code))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadSearchResponse {
    pub matches: Vec<ThreadSearchMatch>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppServerPushedFrame {
    pub id: Option<i64>,
    pub method: String,
    pub params: Value,
}

#[cfg_attr(not(feature = "server"), allow(dead_code))]
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReplayStreamEvent {
    pub delay_ms: u64,
    pub frames: Vec<AppServerPushedFrame>,
}

#[server]
pub async fn list_threads(search_term: Option<String>) -> ServerFnResult<AppServerListResponse> {
    tracing::debug!(search_term = ?search_term.as_deref(), "list threads");
    match list_threads_via_app_server(search_term.as_deref()).await {
        Ok(conversations) => Ok(AppServerListResponse {
            conversations,
            error: None,
        }),
        Err(err) if is_app_server_unavailable(&err) => {
            tracing::warn!(error = %err, "app-server unavailable while listing threads");
            Ok(unavailable_list_response(err))
        }
        Err(err) => Err(ServerFnError::new(err)),
    }
}

#[server]
pub async fn read_thread(thread_id: String) -> ServerFnResult<AppServerThreadResponse> {
    tracing::debug!(thread_id = %thread_id, "read thread");
    match read_thread_via_app_server(&thread_id).await {
        Ok(thread) => Ok(thread_response_from_app_server_thread(thread)),
        Err(err) if is_app_server_unavailable(&err) => {
            tracing::warn!(thread_id = %thread_id, error = %err, "app-server unavailable while reading thread");
            Ok(unavailable_thread_response(err))
        }
        Err(err) => Err(ServerFnError::new(err)),
    }
}

#[server]
pub async fn load_local_image(path: String) -> ServerFnResult<Option<String>> {
    #[cfg(all(feature = "server", not(target_arch = "wasm32")))]
    {
        return tokio::task::spawn_blocking(move || read_local_image_data_url(Path::new(&path)))
            .await
            .map_err(|error| ServerFnError::new(format!("local image task failed: {error}")));
    }

    #[cfg(not(all(feature = "server", not(target_arch = "wasm32"))))]
    {
        let _ = path;
        Ok(None)
    }
}

fn local_image_mime(path: &str) -> Option<&'static str> {
    match path.rsplit('.').next()?.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "avif" => Some("image/avif"),
        _ => None,
    }
}

fn local_image_data_url(path: &str, bytes: &[u8]) -> Option<String> {
    let mime = local_image_mime(path)?;
    if bytes.len() as u64 > MAX_LOCAL_IMAGE_BYTES {
        return None;
    }
    Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn read_local_image_data_url(path: &Path) -> Option<String> {
    let path_string = path.to_str()?;
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_LOCAL_IMAGE_BYTES {
        return None;
    }
    local_image_data_url(path_string, &std::fs::read(path).ok()?)
}

#[server]
pub async fn list_models() -> ServerFnResult<AppServerModelListResponse> {
    tracing::debug!("list models");
    match list_models_via_app_server().await {
        Ok(models) => Ok(AppServerModelListResponse {
            models,
            error: None,
        }),
        Err(err) if is_app_server_unavailable(&err) => {
            tracing::warn!(error = %err, "app-server unavailable while listing models");
            Ok(AppServerModelListResponse {
                models: fallback_models(),
                error: Some(user_facing_error_message(err)),
            })
        }
        Err(err) => Ok(AppServerModelListResponse {
            models: fallback_models(),
            error: Some(err),
        }),
    }
}

#[server]
pub async fn submit_prompt(request: PromptSubmitRequest) -> ServerFnResult<PromptSubmitResponse> {
    let prompt = request.prompt.trim();
    let client_request_id = request.client_request_id.clone();
    let request_thread_id = request.thread_id.clone();
    tracing::debug!(
        client_request_id = ?request.client_request_id.as_deref(),
        thread_id = ?request.thread_id.as_deref(),
        model = ?request.model.as_deref(),
        effort = ?request.effort.as_deref(),
        cwd = ?request.cwd.as_deref(),
        prompt_len = prompt.len(),
        attachments = request.attachments.len(),
        "submit prompt"
    );
    if prompt.is_empty() && request.attachments.is_empty() {
        return Ok(PromptSubmitResponse {
            thread_id: request.thread_id,
            turn_id: None,
            pushed_frames: Vec::new(),
            error: Some("Prompt is empty.".to_string()),
        });
    }

    match submit_prompt_via_app_server(request).await {
        Ok(response) => Ok(response),
        Err(err) => {
            tracing::warn!(
                client_request_id = ?client_request_id.as_deref(),
                thread_id = ?request_thread_id.as_deref(),
                error = %err,
                "submit prompt failed"
            );
            Ok(PromptSubmitResponse {
                thread_id: None,
                turn_id: None,
                pushed_frames: Vec::new(),
                error: Some(user_facing_error_message(err)),
            })
        }
    }
}

#[server]
pub async fn respond_to_pending_request(
    action: PendingRequestAction,
) -> ServerFnResult<PendingRequestResponseResult> {
    tracing::debug!(?action, "respond to pending request");
    match respond_to_pending_request_via_app_server(action).await {
        Ok(()) => Ok(PendingRequestResponseResult { error: None }),
        Err(err) => {
            tracing::warn!(error = %err, "respond to pending request failed");
            Ok(PendingRequestResponseResult {
                error: Some(user_facing_error_message(err)),
            })
        }
    }
}

#[server]
pub async fn stream_turn_updates(thread_id: String) -> ServerFnResult<AppServerStreamResponse> {
    tracing::debug!(thread_id = %thread_id, "stream turn updates");
    match stream_turn_updates_via_app_server(&thread_id).await {
        Ok(response) => Ok(response),
        Err(err) => {
            tracing::warn!(thread_id = %thread_id, error = %err, "stream turn updates failed");
            Ok(AppServerStreamResponse {
                frames: Vec::new(),
                closed: true,
                error: Some(user_facing_error_message(err)),
            })
        }
    }
}

#[server]
pub async fn stream_turn_events(
    thread_id: String,
) -> ServerFnResult<ServerEvents<AppServerStreamResponse>> {
    tracing::debug!(thread_id = %thread_id, "stream turn events");
    Ok(ServerEvents::new(move |mut tx| async move {
        loop {
            let response = match stream_turn_updates_via_app_server_with_timeout(
                &thread_id,
                LIVE_STREAM_EVENT_FRAME_TIMEOUT_MS,
            )
            .await
            {
                Ok(response) => response,
                Err(err) => AppServerStreamResponse {
                    frames: Vec::new(),
                    closed: true,
                    error: Some(user_facing_error_message(err)),
                },
            };
            let should_close = response.closed;
            if should_close || response.error.is_some() || !response.frames.is_empty() {
                tracing::debug!(
                    thread_id = %thread_id,
                    closed = should_close,
                    error = response.error.as_deref(),
                    frame_count = response.frames.len(),
                    frame_methods = ?response
                        .frames
                        .iter()
                        .map(|frame| frame.method.as_str())
                        .collect::<Vec<_>>(),
                    "app-server stream event send"
                );
                write_event_trace(
                    "server_fn:stream_turn_events:send",
                    Some("stream_turn_events"),
                    serde_json::json!({
                        "thread_id": &thread_id,
                        "response": response,
                    }),
                );
                if tx.send(response).await.is_err() {
                    break;
                }
            }
            if should_close {
                break;
            }
        }
    }))
}

#[server]
pub async fn stream_replay_events(
    name: String,
    speed: f64,
) -> ServerFnResult<ServerEvents<AppServerStreamResponse>> {
    tracing::debug!(name = %name, speed, "stream replay events");
    Ok(ServerEvents::new(move |mut tx| async move {
        let events = match load_replay_events(&name) {
            Ok(events) => events,
            Err(error) => {
                let _ = tx
                    .send(AppServerStreamResponse {
                        frames: Vec::new(),
                        closed: true,
                        error: Some(error),
                    })
                    .await;
                return;
            }
        };
        let speed = normalized_replay_speed(speed);
        for event in events {
            let delay_ms = replay_delay_for_speed(event.delay_ms, speed);
            if delay_ms > 0 {
                replay_sleep_ms(delay_ms).await;
            }
            if !event.frames.is_empty()
                && tx
                    .send(AppServerStreamResponse {
                        frames: event.frames,
                        closed: false,
                        error: None,
                    })
                    .await
                    .is_err()
            {
                return;
            }
        }
        let _ = tx
            .send(AppServerStreamResponse {
                frames: Vec::new(),
                closed: true,
                error: None,
            })
            .await;
    }))
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn load_replay_events(name: &str) -> Result<Vec<ReplayStreamEvent>, String> {
    let path = replay_file_path(name)?;
    let data = std::fs::read_to_string(&path)
        .map_err(|err| format!("Could not read replay '{}': {err}", path.display()))?;
    replay_events_from_jsonl(&data)
}

#[cfg(not(all(feature = "server", not(target_arch = "wasm32"))))]
fn load_replay_events(_name: &str) -> Result<Vec<ReplayStreamEvent>, String> {
    Ok(Vec::new())
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn replay_file_path(name: &str) -> Result<std::path::PathBuf, String> {
    let name = name.trim();
    if name.is_empty()
        || !name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return Err("Invalid replay name.".to_string());
    }
    Ok(std::path::Path::new("replays").join(format!("{name}.jsonl")))
}

pub(crate) fn replay_events_from_jsonl(data: &str) -> Result<Vec<ReplayStreamEvent>, String> {
    let mut events = Vec::new();
    for (index, line) in data.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let value: Value = serde_json::from_str(line)
            .map_err(|err| format!("Invalid replay JSONL line {}: {err}", index + 1))?;
        let event = replay_event_from_value(value)
            .map_err(|err| format!("Invalid replay JSONL line {}: {err}", index + 1))?;
        if event.delay_ms > 0 || !event.frames.is_empty() {
            events.push(event);
        }
    }
    Ok(events)
}

fn replay_event_from_value(value: Value) -> Result<ReplayStreamEvent, String> {
    let delay_ms = value
        .get("delayMs")
        .or_else(|| value.get("delay_ms"))
        .and_then(Value::as_u64)
        .unwrap_or_default();
    let frames = replay_frames_from_value(&value)?;
    Ok(ReplayStreamEvent { delay_ms, frames })
}

fn replay_frames_from_value(value: &Value) -> Result<Vec<AppServerPushedFrame>, String> {
    if let Some(frames) = value.get("frames").and_then(Value::as_array) {
        return frames.iter().map(replay_frame_from_value).collect();
    }
    if let Some(frame) = value.get("frame") {
        return replay_frame_from_value(frame).map(|frame| vec![frame]);
    }
    if value.get("method").and_then(Value::as_str).is_some() {
        return replay_frame_from_value(value).map(|frame| vec![frame]);
    }
    match value.get("event").and_then(Value::as_str) {
        Some("delay") | Some("comment") => Ok(Vec::new()),
        Some(other) => Err(format!("unsupported replay event '{other}'")),
        None => Err("expected method, frame, frames, or event".to_string()),
    }
}

fn replay_frame_from_value(value: &Value) -> Result<AppServerPushedFrame, String> {
    let method = value
        .get("method")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|method| !method.is_empty())
        .ok_or_else(|| "frame is missing method".to_string())?;
    Ok(AppServerPushedFrame {
        id: value.get("id").and_then(Value::as_i64),
        method: method.to_string(),
        params: value.get("params").cloned().unwrap_or(Value::Null),
    })
}

pub(crate) fn replay_delay_for_speed(delay_ms: u64, speed: f64) -> u64 {
    let speed = normalized_replay_speed(speed);
    ((delay_ms as f64) / speed).round() as u64
}

fn normalized_replay_speed(speed: f64) -> f64 {
    if speed.is_finite() && speed > 0.0 {
        speed
    } else {
        1.0
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn replay_sleep_ms(delay_ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
}

#[cfg(not(all(feature = "server", not(target_arch = "wasm32"))))]
async fn replay_sleep_ms(_delay_ms: u64) {}

#[server]
pub async fn archive_thread(thread_id: String) -> ServerFnResult<AppServerActionResponse> {
    tracing::debug!(thread_id = %thread_id, "archive thread");
    match archive_thread_via_app_server(&thread_id).await {
        Ok(()) => Ok(AppServerActionResponse { error: None }),
        Err(err) => {
            tracing::warn!(thread_id = %thread_id, error = %err, "archive thread failed");
            Ok(AppServerActionResponse {
                error: Some(user_facing_error_message(err)),
            })
        }
    }
}

#[server]
pub async fn rename_thread(
    thread_id: String,
    name: String,
) -> ServerFnResult<AppServerActionResponse> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Ok(AppServerActionResponse {
            error: Some("Conversation title cannot be empty.".to_string()),
        });
    }
    if name.chars().count() > 200 {
        return Ok(AppServerActionResponse {
            error: Some("Conversation title is too long.".to_string()),
        });
    }

    tracing::debug!(thread_id = %thread_id, name_len = name.len(), "rename thread");
    match rename_thread_via_app_server(&thread_id, &name).await {
        Ok(()) => Ok(AppServerActionResponse { error: None }),
        Err(err) => {
            tracing::warn!(thread_id = %thread_id, error = %err, "rename thread failed");
            Ok(AppServerActionResponse {
                error: Some(user_facing_error_message(err)),
            })
        }
    }
}

#[server]
pub async fn interrupt_turn(
    thread_id: String,
    turn_id: String,
) -> ServerFnResult<AppServerActionResponse> {
    tracing::debug!(thread_id = %thread_id, turn_id = %turn_id, "interrupt turn");
    match interrupt_turn_via_app_server(&thread_id, &turn_id).await {
        Ok(()) => Ok(AppServerActionResponse { error: None }),
        Err(err) => {
            tracing::warn!(thread_id = %thread_id, turn_id = %turn_id, error = %err, "interrupt turn failed");
            Ok(AppServerActionResponse {
                error: Some(user_facing_error_message(err)),
            })
        }
    }
}

#[server]
pub async fn steer_turn(request: TurnSteerRequest) -> ServerFnResult<TurnSteerResponse> {
    let prompt = request.prompt.trim();
    tracing::debug!(
        thread_id = %request.thread_id,
        expected_turn_id = %request.expected_turn_id,
        prompt_len = prompt.len(),
        attachments = request.attachments.len(),
        "steer turn"
    );
    if prompt.is_empty() && request.attachments.is_empty() {
        return Ok(TurnSteerResponse {
            turn_id: None,
            pushed_frames: Vec::new(),
            error: Some("Steer message is empty.".to_string()),
        });
    }

    match steer_turn_via_app_server(&request).await {
        Ok(turn_id) => Ok(TurnSteerResponse {
            turn_id,
            pushed_frames: Vec::new(),
            error: None,
        }),
        Err(err) => {
            tracing::warn!(thread_id = %request.thread_id, expected_turn_id = %request.expected_turn_id, error = %err, "steer turn failed");
            Ok(TurnSteerResponse {
                turn_id: None,
                pushed_frames: Vec::new(),
                error: Some(user_facing_error_message(err)),
            })
        }
    }
}

#[server]
pub async fn search_threads(search_term: String) -> ServerFnResult<ThreadSearchResponse> {
    let search_term = search_term.trim();
    tracing::debug!(search_term_len = search_term.len(), "search threads");
    if search_term.is_empty() {
        return Ok(ThreadSearchResponse {
            matches: Vec::new(),
            error: None,
        });
    }

    match search_threads_via_app_server(search_term).await {
        Ok(matches) => Ok(ThreadSearchResponse {
            matches,
            error: None,
        }),
        Err(err) if is_app_server_unavailable(&err) => {
            tracing::warn!(error = %err, "app-server unavailable while searching threads");
            Ok(ThreadSearchResponse {
                matches: Vec::new(),
                error: Some(user_facing_error_message(err)),
            })
        }
        Err(err) => Err(ServerFnError::new(err)),
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn list_threads_via_app_server(
    search_term: Option<&str>,
) -> Result<Vec<ConversationSummary>, String> {
    tracing::debug!(search_term = ?search_term, "app-server thread/list");
    let mut client = AppServerClient::connect(&app_server_url()).await?;
    // The sidebar only needs the most recent page. Walking the entire cursor
    // chain blocks the resource (and therefore leaves the sidebar spinner up)
    // for accounts with a large conversation history. Search is applied by
    // app-server, so a focused query still returns its first matching page.
    let result = client
        .request("thread/list", thread_list_params(None, search_term))
        .await?;
    let conversations: Vec<ConversationSummary> = result["data"]
        .as_array()
        .map(|threads| threads.iter().map(summary_from_thread).collect())
        .unwrap_or_default();
    tracing::debug!(
        count = conversations.len(),
        has_more = result
            .get("nextCursor")
            .is_some_and(|value| !value.is_null()),
        "app-server thread/list complete"
    );
    Ok(conversations)
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn archive_thread_via_app_server(thread_id: &str) -> Result<(), String> {
    tracing::debug!(thread_id = %thread_id, "thread/archive via app-server");
    let mut client = AppServerClient::connect(&app_server_url()).await?;
    client
        .request("thread/archive", thread_archive_params(thread_id))
        .await
        .map(|_| ())
}

#[cfg(not(all(feature = "server", not(target_arch = "wasm32"))))]
#[allow(dead_code)]
async fn archive_thread_via_app_server(_thread_id: &str) -> Result<(), String> {
    tracing::warn!("thread/archive requires the server runtime");
    Err("thread/archive requires the server runtime".to_string())
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn rename_thread_via_app_server(thread_id: &str, name: &str) -> Result<(), String> {
    tracing::debug!(thread_id = %thread_id, name_len = name.len(), "thread/name/set via app-server");
    let mut client = AppServerClient::connect(&app_server_url()).await?;
    client
        .request("thread/name/set", thread_name_set_params(thread_id, name))
        .await
        .map(|_| ())
}

#[cfg(not(all(feature = "server", not(target_arch = "wasm32"))))]
#[allow(dead_code)]
async fn rename_thread_via_app_server(_thread_id: &str, _name: &str) -> Result<(), String> {
    tracing::warn!("thread/name/set requires the server runtime");
    Err("thread/name/set requires the server runtime".to_string())
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn interrupt_turn_via_app_server(thread_id: &str, turn_id: &str) -> Result<(), String> {
    tracing::debug!(thread_id = %thread_id, turn_id = %turn_id, "turn/interrupt via app-server");
    let mut client = AppServerClient::connect(&app_server_url()).await?;
    client
        .request("turn/interrupt", turn_interrupt_params(thread_id, turn_id))
        .await
        .map(|_| ())
}

#[cfg(not(all(feature = "server", not(target_arch = "wasm32"))))]
#[allow(dead_code)]
async fn interrupt_turn_via_app_server(_thread_id: &str, _turn_id: &str) -> Result<(), String> {
    tracing::warn!("turn/interrupt requires the server runtime");
    Err("turn/interrupt requires the server runtime".to_string())
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn steer_turn_via_app_server(request: &TurnSteerRequest) -> Result<Option<String>, String> {
    tracing::debug!(
        thread_id = %request.thread_id,
        expected_turn_id = %request.expected_turn_id,
        prompt_len = request.prompt.trim().len(),
        "app-server turn/steer"
    );
    let client = AppServerClient::connect(&app_server_url()).await?;
    steer_turn_with_client(client, request).await
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn steer_turn_with_client(
    mut client: AppServerClient,
    request: &TurnSteerRequest,
) -> Result<Option<String>, String> {
    let result = match client
        .request("turn/steer", turn_steer_params(request))
        .await
    {
        Ok(result) => result,
        Err(err) if should_resume_before_retrying_turn(&err, "turn/steer", &request.thread_id) => {
            tracing::warn!(
                thread_id = %request.thread_id,
                expected_turn_id = %request.expected_turn_id,
                error = %err,
                "turn/steer target not loaded; resuming thread"
            );
            let resume_request = thread_action_resume_request(&request.thread_id);
            resume_thread(&mut client, &request.thread_id, &resume_request).await?;
            client
                .request("turn/steer", turn_steer_params(request))
                .await?
        }
        Err(err) => return Err(err),
    };
    Ok(result["turnId"].as_str().map(String::from))
}

#[cfg(not(all(feature = "server", not(target_arch = "wasm32"))))]
#[allow(dead_code)]
async fn steer_turn_via_app_server(_request: &TurnSteerRequest) -> Result<Option<String>, String> {
    tracing::warn!("turn/steer requires the server runtime");
    Err("turn/steer requires the server runtime".to_string())
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn search_threads_via_app_server(
    search_term: &str,
) -> Result<Vec<ThreadSearchMatch>, String> {
    tracing::debug!(
        search_term_len = search_term.len(),
        "app-server thread/search"
    );
    let mut client = AppServerClient::connect(&app_server_url()).await?;
    let result = client
        .request("thread/search", thread_search_params(search_term, 50))
        .await?;
    let matches: Vec<ThreadSearchMatch> = result["data"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| ThreadSearchMatch {
                    thread: summary_from_thread(&item["thread"]),
                    snippet: item["snippet"].as_str().map(String::from),
                })
                .collect()
        })
        .unwrap_or_default();
    tracing::debug!(count = matches.len(), "app-server thread/search complete");
    Ok(matches)
}

#[cfg(not(all(feature = "server", not(target_arch = "wasm32"))))]
#[allow(dead_code)]
async fn search_threads_via_app_server(
    _search_term: &str,
) -> Result<Vec<ThreadSearchMatch>, String> {
    tracing::warn!("thread/search requires the server runtime");
    Err("thread/search requires the server runtime".to_string())
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn read_thread_via_app_server(thread_id: &str) -> Result<AppServerThread, String> {
    tracing::debug!(thread_id = %thread_id, "app-server thread/read");
    let mut client = AppServerClient::connect(&app_server_url()).await?;
    let result = client
        .request(
            "thread/read",
            serde_json::json!({
                "threadId": thread_id,
                "includeTurns": true,
            }),
        )
        .await?;
    let thread = result
        .get("thread")
        .ok_or_else(|| "thread/read returned no thread".to_string())?;
    let thread = AppServerThread {
        summary: summary_from_thread(thread),
        turns: turns_from_thread(thread),
        error: thread_error_message(thread),
    };
    tracing::debug!(thread_id = %thread_id, turns = thread.turns.len(), "app-server thread/read complete");
    Ok(thread)
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn list_models_via_app_server() -> Result<Vec<ModelSummary>, String> {
    tracing::debug!("app-server model/list");
    let mut client = AppServerClient::connect(&app_server_url()).await?;
    let mut models = Vec::new();
    let mut cursor = None::<String>;
    let mut seen_cursors = std::collections::BTreeSet::new();
    loop {
        let result = client
            .request(
                "model/list",
                serde_json::json!({
                    "cursor": cursor,
                    "includeHidden": false,
                    "limit": 200,
                }),
            )
            .await?;
        if let Some(data) = result["data"].as_array() {
            models.extend(data.iter().map(model_from_value));
        }
        cursor = result
            .get("nextCursor")
            .and_then(|value| value.as_str())
            .map(str::to_owned);
        if let Some(next_cursor) = &cursor {
            if !seen_cursors.insert(next_cursor.clone()) {
                return Err("model/list repeated a cursor".to_string());
            }
        } else {
            break;
        }
    }
    if models.is_empty() {
        tracing::debug!("app-server model/list empty; using fallback models");
        Ok(fallback_models())
    } else {
        tracing::debug!(count = models.len(), "app-server model/list complete");
        Ok(models)
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn submit_prompt_via_app_server(
    request: PromptSubmitRequest,
) -> Result<PromptSubmitResponse, String> {
    tracing::debug!(
        client_request_id = ?request.client_request_id.as_deref(),
        thread_id = ?request.thread_id.as_deref(),
        model = ?request.model.as_deref(),
        effort = ?request.effort.as_deref(),
        cwd = ?request.cwd.as_deref(),
        prompt_len = request.prompt.trim().len(),
        attachments = request.attachments.len(),
        "app-server turn/start"
    );
    let client = AppServerClient::connect(&app_server_url()).await?;
    submit_prompt_with_client(client, request).await
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn submit_prompt_with_client(
    mut client: AppServerClient,
    request: PromptSubmitRequest,
) -> Result<PromptSubmitResponse, String> {
    let requested_existing_thread = request
        .thread_id
        .as_deref()
        .is_some_and(|id| !id.trim().is_empty());
    let thread_id = match request
        .thread_id
        .as_deref()
        .filter(|id| !id.trim().is_empty())
    {
        Some(thread_id) => thread_id.to_string(),
        None => start_thread(&mut client, &request).await?,
    };

    if requested_existing_thread {
        resume_thread(&mut client, &thread_id, &request).await?;
    }

    let result = match client
        .request("turn/start", turn_start_params(&thread_id, &request))
        .await
    {
        Ok(result) => result,
        Err(err)
            if requested_existing_thread
                && should_resume_before_retrying_turn(&err, "turn/start", &thread_id) =>
        {
            tracing::warn!(
                client_request_id = ?request.client_request_id.as_deref(),
                thread_id = %thread_id,
                error = %err,
                "turn/start target not loaded; resuming thread"
            );
            resume_thread(&mut client, &thread_id, &request).await?;
            let result = client
                .request("turn/start", turn_start_params(&thread_id, &request))
                .await?;
            let turn_id = turn_start_id_from_result(&result)?;
            let pushed_frames = client.take_pending_frames();
            store_client_for_live_turn(&thread_id, client, &pushed_frames);
            tracing::debug!(client_request_id = ?request.client_request_id.as_deref(), thread_id = %thread_id, turn_id = %turn_id, frames = pushed_frames.len(), "app-server turn/start complete after resume");
            return Ok(PromptSubmitResponse {
                thread_id: Some(thread_id),
                turn_id: Some(turn_id),
                pushed_frames,
                error: None,
            });
        }
        Err(err)
            if should_retry_missing_thread_with_fresh_thread(
                requested_existing_thread,
                &err,
                &thread_id,
            ) =>
        {
            tracing::warn!(
                client_request_id = ?request.client_request_id.as_deref(),
                thread_id = %thread_id,
                error = %err,
                "thread/start target missing; retrying with a fresh thread"
            );
            let thread_id = start_thread(&mut client, &request).await?;
            let result = client
                .request("turn/start", turn_start_params(&thread_id, &request))
                .await?;
            let turn_id = turn_start_id_from_result(&result)?;
            let pushed_frames = client.take_pending_frames();
            store_client_for_live_turn(&thread_id, client, &pushed_frames);
            tracing::debug!(client_request_id = ?request.client_request_id.as_deref(), thread_id = %thread_id, turn_id = %turn_id, frames = pushed_frames.len(), "app-server turn/start complete after retry");
            return Ok(PromptSubmitResponse {
                thread_id: Some(thread_id),
                turn_id: Some(turn_id),
                pushed_frames,
                error: None,
            });
        }
        Err(err) => {
            tracing::warn!(
                client_request_id = ?request.client_request_id.as_deref(),
                thread_id = %thread_id,
                requested_existing_thread,
                error = %err,
                "app-server turn/start failed"
            );
            return Err(err);
        }
    };
    let turn_id = turn_start_id_from_result(&result)?;
    let pushed_frames = client.take_pending_frames();
    store_client_for_live_turn(&thread_id, client, &pushed_frames);
    tracing::debug!(client_request_id = ?request.client_request_id.as_deref(), thread_id = %thread_id, turn_id = %turn_id, frames = pushed_frames.len(), "app-server turn/start complete");
    Ok(PromptSubmitResponse {
        thread_id: Some(thread_id),
        turn_id: Some(turn_id),
        pushed_frames,
        error: None,
    })
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn stream_turn_updates_via_app_server(
    thread_id: &str,
) -> Result<AppServerStreamResponse, String> {
    stream_turn_updates_via_app_server_with_timeout(thread_id, LIVE_STREAM_FRAME_TIMEOUT_MS).await
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn stream_turn_updates_via_app_server_with_timeout(
    thread_id: &str,
    timeout_ms: u64,
) -> Result<AppServerStreamResponse, String> {
    let url = app_server_url();
    stream_turn_updates_via_app_server_with_timeout_and_url(thread_id, timeout_ms, &url).await
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn stream_turn_updates_via_app_server_with_timeout_and_url(
    thread_id: &str,
    timeout_ms: u64,
    app_server_url: &str,
) -> Result<AppServerStreamResponse, String> {
    if thread_has_pending_request(thread_id) {
        tokio::time::sleep(std::time::Duration::from_millis(timeout_ms)).await;
        return Ok(AppServerStreamResponse {
            frames: Vec::new(),
            closed: false,
            error: None,
        });
    }

    let Some(mut client) = take_client_for_live_turn(thread_id) else {
        write_event_trace(
            "app_server:stream_tick",
            Some("stream_turn_updates"),
            serde_json::json!({
                "thread_id": thread_id,
                "closed": true,
                "frames": [],
                "error": null,
                "reason": "no_live_turn_client",
            }),
        );
        return Ok(AppServerStreamResponse {
            frames: Vec::new(),
            closed: true,
            error: None,
        });
    };

    let frames_result = client
        .drain_pushed_frames(LIVE_STREAM_MAX_FRAMES_PER_TICK, timeout_ms)
        .await;
    match frames_result {
        Ok((mut frames, closed)) => {
            let mut closed = closed || app_server_frames_end_turn(&frames);
            if closed && !app_server_frames_end_turn(&frames) {
                match reconnect_live_turn_client(thread_id, app_server_url).await {
                    Ok(mut reconnected) => {
                        let pending_frames = reconnected.take_pending_frames();
                        frames.extend(pending_frames);
                        closed = app_server_frames_end_turn(&frames);
                        if !closed {
                            store_live_turn_client(thread_id, reconnected);
                        }
                    }
                    Err(err) => {
                        tracing::warn!(
                            thread_id,
                            error = %err,
                            "app-server stream reconnect failed"
                        );
                        write_event_trace(
                            "app_server:stream_tick",
                            Some("stream_turn_updates"),
                            serde_json::json!({
                                "thread_id": thread_id,
                                "closed": true,
                                "frames": &frames,
                                "error": user_facing_error_message(&err),
                                "reason": "reconnect_failed",
                            }),
                        );
                        return Ok(AppServerStreamResponse {
                            frames,
                            closed: true,
                            error: Some(user_facing_error_message(err)),
                        });
                    }
                }
            } else if !closed {
                store_live_turn_client(thread_id, client);
            }

            if closed || !frames.is_empty() {
                tracing::debug!(
                    thread_id,
                    closed,
                    frame_count = frames.len(),
                    frame_methods = ?frames.iter().map(|frame| frame.method.as_str()).collect::<Vec<_>>(),
                    "app-server stream drained frames"
                );
            } else {
                tracing::trace!(thread_id, "app-server stream empty tick");
            }
            register_pending_requests_for_thread(thread_id, &frames);
            write_event_trace(
                "app_server:stream_tick",
                Some("stream_turn_updates"),
                serde_json::json!({
                    "thread_id": thread_id,
                    "closed": closed,
                    "frames": &frames,
                    "error": null,
                }),
            );
            Ok(AppServerStreamResponse {
                frames,
                closed,
                error: None,
            })
        }
        Err(err) if is_reconnectable_stream_error(&err) => {
            match reconnect_live_turn_client(thread_id, app_server_url).await {
                Ok(mut reconnected) => {
                    let frames = reconnected.take_pending_frames();
                    let closed = app_server_frames_end_turn(&frames);
                    register_pending_requests_for_thread(thread_id, &frames);
                    if !closed {
                        store_live_turn_client(thread_id, reconnected);
                    }
                    Ok(AppServerStreamResponse {
                        frames,
                        closed,
                        error: None,
                    })
                }
                Err(reconnect_err) => {
                    let error = user_facing_error_message(reconnect_err);
                    write_event_trace(
                        "app_server:stream_tick",
                        Some("stream_turn_updates"),
                        serde_json::json!({
                            "thread_id": thread_id,
                            "closed": true,
                            "frames": [],
                            "error": &error,
                            "reason": "reconnect_after_receive_error_failed",
                        }),
                    );
                    Ok(AppServerStreamResponse {
                        frames: Vec::new(),
                        closed: true,
                        error: Some(error),
                    })
                }
            }
        }
        Err(err) => {
            write_event_trace(
                "app_server:stream_tick",
                Some("stream_turn_updates"),
                serde_json::json!({
                    "thread_id": thread_id,
                    "closed": true,
                    "frames": [],
                    "error": &err,
                }),
            );
            Ok(AppServerStreamResponse {
                frames: Vec::new(),
                closed: true,
                error: Some(err),
            })
        }
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn reconnect_live_turn_client(
    thread_id: &str,
    app_server_url: &str,
) -> Result<AppServerClient, String> {
    tracing::debug!(thread_id = %thread_id, "app-server live stream reconnect");
    let mut client = AppServerClient::connect(app_server_url).await?;
    let request = thread_action_resume_request(thread_id);
    resume_thread(&mut client, thread_id, &request).await?;
    Ok(client)
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn is_reconnectable_stream_error(error: &str) -> bool {
    error.starts_with("stream receive failed:")
}

fn app_server_frames_end_turn(frames: &[AppServerPushedFrame]) -> bool {
    frames.iter().any(|frame| {
        frame.method == "turn/completed"
            || (frame.method == "error" && !frame.params["willRetry"].as_bool().unwrap_or(false))
    })
}

#[cfg(not(all(feature = "server", not(target_arch = "wasm32"))))]
#[allow(dead_code)]
async fn stream_turn_updates_via_app_server(
    _thread_id: &str,
) -> Result<AppServerStreamResponse, String> {
    tracing::warn!("app-server streaming requires the server runtime");
    Err("app-server streaming requires the server runtime".to_string())
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn respond_to_pending_request_via_app_server(
    action: PendingRequestAction,
) -> Result<(), String> {
    tracing::debug!(request_id = action.request_id, method = %action.method, "responding to pending request");
    let result = pending_request_response_payload(&action.response);
    let (thread_id, mut client) = take_client_for_pending_request(action.request_id)?;
    client.send_response(action.request_id, result).await?;
    remove_pending_request(action.request_id);
    store_live_turn_client(&thread_id, client);
    Ok(())
}

#[cfg(not(all(feature = "server", not(target_arch = "wasm32"))))]
#[allow(dead_code)]
async fn respond_to_pending_request_via_app_server(
    _action: PendingRequestAction,
) -> Result<(), String> {
    tracing::warn!("app-server responses require the server runtime");
    Err("app-server responses require the server runtime".to_string())
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn start_thread(
    client: &mut AppServerClient,
    request: &PromptSubmitRequest,
) -> Result<String, String> {
    tracing::debug!(
        client_request_id = ?request.client_request_id.as_deref(),
        model = ?request.model.as_deref(),
        cwd = ?request.cwd.as_deref(),
        "app-server thread/start"
    );
    let result = client
        .request("thread/start", thread_start_params(request))
        .await?;
    result["thread"]["id"]
        .as_str()
        .ok_or_else(|| "thread/start returned no thread id".to_string())
        .map(str::to_string)
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn resume_thread(
    client: &mut AppServerClient,
    thread_id: &str,
    request: &PromptSubmitRequest,
) -> Result<(), String> {
    tracing::debug!(
        client_request_id = ?request.client_request_id.as_deref(),
        thread_id = %thread_id,
        model = ?request.model.as_deref(),
        cwd = ?request.cwd.as_deref(),
        "app-server thread/resume"
    );
    client
        .request("thread/resume", thread_resume_params(thread_id, request))
        .await
        .map(|_| ())
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
type AppServerWs =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
struct AppServerClient {
    ws: AppServerWs,
    next_id: i64,
    pending_frames: Vec<AppServerPushedFrame>,
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
impl AppServerClient {
    async fn connect(url: &str) -> Result<Self, String> {
        tracing::debug!(url = %url, "opening app-server websocket");
        let (ws, _) = tokio_tungstenite::connect_async(url).await.map_err(|err| {
            tracing::warn!(url = %url, error = %err, "app-server websocket open failed");
            format!("WebSocket open failed: {err}")
        })?;
        let mut client = Self {
            ws,
            next_id: 1,
            pending_frames: Vec::new(),
        };
        client.initialize().await.map_err(|err| {
            tracing::warn!(url = %url, error = %err, "app-server client initialize failed");
            err
        })?;
        tracing::debug!(url = %url, "app-server websocket ready");
        Ok(client)
    }

    async fn initialize(&mut self) -> Result<(), String> {
        tracing::trace!("initializing app-server client");
        self.request_raw(
            "initialize",
            serde_json::json!({
                "clientInfo": {
                    "name": "codex_fast_ui",
                    "title": "Codex Fast UI",
                    "version": env!("CARGO_PKG_VERSION"),
                },
                "capabilities": {
                    "experimentalApi": true,
                },
            }),
        )
        .await?;
        app_server_notify(&mut self.ws, "initialized", serde_json::json!({})).await
    }

    async fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        tracing::trace!(method = %method, "app-server request");
        self.request_raw(method, params).await
    }

    async fn request_raw(&mut self, method: &str, params: Value) -> Result<Value, String> {
        tracing::trace!(method = %method, "app-server request raw");
        app_server_round_trip(
            &mut self.ws,
            &mut self.next_id,
            &mut self.pending_frames,
            method,
            params,
        )
        .await
    }

    fn take_pending_frames(&mut self) -> Vec<AppServerPushedFrame> {
        std::mem::take(&mut self.pending_frames)
    }

    async fn send_response(&mut self, id: i64, result: Value) -> Result<(), String> {
        app_server_response(&mut self.ws, id, result).await
    }

    async fn drain_pushed_frames(
        &mut self,
        max_frames: usize,
        timeout_ms: u64,
    ) -> Result<(Vec<AppServerPushedFrame>, bool), String> {
        let mut frames = Vec::new();
        while frames.len() < max_frames {
            let (frame, closed) = app_server_next_pushed_frame(&mut self.ws, timeout_ms).await?;
            if closed {
                return Ok((frames, true));
            }
            match frame {
                Some(frame) => frames.push(frame),
                None => break,
            }
        }
        Ok((frames, false))
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
static LIVE_TURN_CLIENTS: OnceLock<Mutex<HashMap<String, AppServerClient>>> = OnceLock::new();
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
static PENDING_REQUEST_THREADS: OnceLock<Mutex<HashMap<i64, String>>> = OnceLock::new();

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn live_turn_clients() -> &'static Mutex<HashMap<String, AppServerClient>> {
    LIVE_TURN_CLIENTS.get_or_init(|| Mutex::new(HashMap::new()))
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn pending_request_threads() -> &'static Mutex<HashMap<i64, String>> {
    PENDING_REQUEST_THREADS.get_or_init(|| Mutex::new(HashMap::new()))
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn store_client_for_live_turn(
    thread_id: &str,
    client: AppServerClient,
    frames: &[AppServerPushedFrame],
) {
    register_pending_requests_for_thread(thread_id, frames);
    store_live_turn_client(thread_id, client);
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn store_live_turn_client(thread_id: &str, client: AppServerClient) {
    live_turn_clients()
        .lock()
        .expect("live turn clients lock")
        .insert(thread_id.to_string(), client);
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn take_client_for_live_turn(thread_id: &str) -> Option<AppServerClient> {
    live_turn_clients()
        .lock()
        .expect("live turn clients lock")
        .remove(thread_id)
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn register_pending_requests_for_thread(thread_id: &str, frames: &[AppServerPushedFrame]) {
    let request_ids = frames
        .iter()
        .filter_map(|frame| frame.id)
        .collect::<Vec<_>>();
    if request_ids.is_empty() {
        return;
    }

    tracing::debug!(
        frame_count = frames.len(),
        request_count = request_ids.len(),
        "registering app-server pending requests"
    );
    let mut requests = pending_request_threads()
        .lock()
        .expect("pending request thread map lock");
    for request_id in request_ids {
        requests.insert(request_id, thread_id.to_string());
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn thread_has_pending_request(thread_id: &str) -> bool {
    pending_request_threads()
        .lock()
        .expect("pending request thread map lock")
        .values()
        .any(|pending_thread_id| pending_thread_id == thread_id)
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn remove_pending_request(request_id: i64) {
    pending_request_threads()
        .lock()
        .expect("pending request thread map lock")
        .remove(&request_id);
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn take_client_for_pending_request(request_id: i64) -> Result<(String, AppServerClient), String> {
    tracing::trace!(request_id, "taking app-server client for pending request");
    let thread_id = pending_request_threads()
        .lock()
        .expect("pending request thread map lock")
        .get(&request_id)
        .cloned()
        .ok_or_else(|| "pending app-server request is no longer available".to_string())?;
    let client = take_client_for_live_turn(&thread_id)
        .ok_or_else(|| "pending app-server connection is no longer available".to_string())?;
    Ok((thread_id, client))
}

#[derive(Debug, Clone, PartialEq)]
enum AppServerFrame {
    Response {
        id: i64,
        result: Option<Value>,
        error: Option<Value>,
    },
    Request(AppServerPushedFrame),
    Notification(AppServerPushedFrame),
    Unknown(Value),
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn app_server_round_trip<S>(
    ws: &mut S,
    next_id: &mut i64,
    pending_frames: &mut Vec<AppServerPushedFrame>,
    method: &str,
    params: Value,
) -> Result<Value, String>
where
    S: futures_util::Sink<
            tokio_tungstenite::tungstenite::Message,
            Error = tokio_tungstenite::tungstenite::Error,
        > + futures_util::Stream<
            Item = Result<
                tokio_tungstenite::tungstenite::Message,
                tokio_tungstenite::tungstenite::Error,
            >,
        > + Unpin,
{
    let id = *next_id;
    *next_id += 1;
    let started_at = Instant::now();
    let params_summary = app_server_params_summary(&params);
    tracing::debug!(method = %method, id, params = %params_summary, "app-server round trip start");
    write_event_trace(
        "app_server:request",
        Some(method),
        serde_json::json!({
            "id": id,
            "params": &params,
        }),
    );
    let message = serde_json::json!({
        "id": id,
        "method": method,
        "params": params,
    })
    .to_string();
    ws.send(tokio_tungstenite::tungstenite::Message::Text(
        message.into(),
    ))
    .await
    .map_err(|err| {
        tracing::warn!(method = %method, error = %err, "app-server send failed");
        write_event_trace(
            "app_server:send_error",
            Some(method),
            serde_json::json!({
                "id": id,
                "error": err.to_string(),
            }),
        );
        format!("{method} send failed: {err}")
    })?;
    loop {
        let Some(frame) = ws.next().await else {
            tracing::warn!(method = %method, id, "app-server response stream closed");
            write_event_trace(
                "app_server:closed",
                Some(method),
                serde_json::json!({
                    "id": id,
                }),
            );
            return Err(format!("{method} response stream closed"));
        };
        let frame = frame.map_err(|err| {
            tracing::warn!(method = %method, id, error = %err, "app-server receive failed");
            write_event_trace(
                "app_server:receive_error",
                Some(method),
                serde_json::json!({
                    "id": id,
                    "error": err.to_string(),
                }),
            );
            format!("{method} receive failed: {err}")
        })?;
        let tokio_tungstenite::tungstenite::Message::Text(raw) = frame else {
            continue;
        };
        let frame: Value = serde_json::from_str(&raw).map_err(|err| {
            tracing::warn!(method = %method, id, error = %err, "app-server returned invalid JSON");
            write_event_trace(
                "app_server:invalid_json",
                Some(method),
                serde_json::json!({
                    "id": id,
                    "raw": raw.to_string(),
                    "error": err.to_string(),
                }),
            );
            format!("{method} returned invalid JSON: {err}")
        })?;
        write_event_trace(
            "app_server:frame",
            Some(method),
            serde_json::json!({
                "request_id": id,
                "frame": &frame,
            }),
        );
        match classify_app_server_frame(frame) {
            AppServerFrame::Response {
                id: response_id,
                result,
                error,
            } if response_id == id => {
                if let Some(error) = error {
                    tracing::warn!(method = %method, id, params = %params_summary, error = %error, "app-server round trip failed");
                    write_event_trace(
                        "app_server:response_error",
                        Some(method),
                        serde_json::json!({
                            "id": id,
                            "error": &error,
                            "elapsed_ms": started_at.elapsed().as_millis() as u64,
                        }),
                    );
                    return Err(app_server_rpc_error_text(method, &error));
                }
                tracing::debug!(method = %method, id, params = %params_summary, elapsed_ms = started_at.elapsed().as_millis() as u64, "app-server round trip complete");
                write_event_trace(
                    "app_server:response",
                    Some(method),
                    serde_json::json!({
                        "id": id,
                        "result": &result,
                        "elapsed_ms": started_at.elapsed().as_millis() as u64,
                    }),
                );
                return Ok(result.unwrap_or(Value::Null));
            }
            AppServerFrame::Request(request) | AppServerFrame::Notification(request) => {
                tracing::trace!(method = %method, id, pushed_method = %request.method, "queued pushed frame");
                pending_frames.push(request);
            }
            AppServerFrame::Response { .. } | AppServerFrame::Unknown(_) => {}
        }
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn app_server_next_pushed_frame<S>(
    ws: &mut S,
    timeout_ms: u64,
) -> Result<(Option<AppServerPushedFrame>, bool), String>
where
    S: futures_util::Stream<
            Item = Result<
                tokio_tungstenite::tungstenite::Message,
                tokio_tungstenite::tungstenite::Error,
            >,
        > + Unpin,
{
    let deadline = std::time::Duration::from_millis(timeout_ms);
    loop {
        let frame = match tokio::time::timeout(deadline, ws.next()).await {
            Ok(Some(frame)) => frame.map_err(|err| format!("stream receive failed: {err}"))?,
            Ok(None) => return Ok((None, true)),
            Err(_) => return Ok((None, false)),
        };
        let tokio_tungstenite::tungstenite::Message::Text(raw) = frame else {
            continue;
        };
        let frame: Value = serde_json::from_str(&raw)
            .map_err(|err| format!("stream returned invalid JSON: {err}"))?;
        write_event_trace(
            "app_server:stream_frame",
            None,
            serde_json::json!({
                "frame": &frame,
            }),
        );
        match classify_app_server_frame(frame) {
            AppServerFrame::Request(request) | AppServerFrame::Notification(request) => {
                return Ok((Some(request), false));
            }
            AppServerFrame::Response { .. } | AppServerFrame::Unknown(_) => {}
        }
    }
}

fn classify_app_server_frame(value: Value) -> AppServerFrame {
    let id = value.get("id").and_then(Value::as_i64);
    let method = value.get("method").and_then(Value::as_str);

    match (id, method) {
        (Some(id), None) => AppServerFrame::Response {
            id,
            result: value.get("result").cloned(),
            error: value.get("error").cloned(),
        },
        (Some(id), Some(method)) => AppServerFrame::Request(AppServerPushedFrame {
            id: Some(id),
            method: method.to_string(),
            params: value.get("params").cloned().unwrap_or(Value::Null),
        }),
        (None, Some(method)) => AppServerFrame::Notification(AppServerPushedFrame {
            id: None,
            method: method.to_string(),
            params: value.get("params").cloned().unwrap_or(Value::Null),
        }),
        (None, None) => AppServerFrame::Unknown(value),
    }
}

pub(crate) fn pending_requests_from_frames(
    frames: &[AppServerPushedFrame],
) -> Vec<PendingAppRequest> {
    frames
        .iter()
        .filter_map(pending_request_from_frame)
        .collect()
}

pub(crate) fn pending_request_from_frame(
    frame: &AppServerPushedFrame,
) -> Option<PendingAppRequest> {
    let request_id = frame.id?;
    let params = &frame.params;
    let thread_id = params["threadId"].as_str().map(String::from);
    let turn_id = params["turnId"].as_str().map(String::from);
    let item_id = params["itemId"].as_str().map(String::from);
    let request = match frame.method.as_str() {
        "item/commandExecution/requestApproval" => {
            let command = string_or_json(&params["command"]);
            let reason = params["reason"].as_str().map(String::from);
            let cwd = string_or_json_option(params.get("cwd"));
            let decisions = approval_decisions(params.get("availableDecisions"));
            PendingAppRequest {
                request_id,
                method: frame.method.clone(),
                title: "Command approval".to_string(),
                body: non_empty_string(reason.as_deref()).unwrap_or_else(|| command.clone()),
                thread_id,
                turn_id,
                item_id,
                kind: PendingAppRequestKind::CommandApproval {
                    command,
                    cwd,
                    reason,
                    decisions,
                },
                raw_params: params.clone(),
            }
        }
        "item/fileChange/requestApproval" => {
            let reason = params["reason"].as_str().map(String::from);
            let grant_root = string_or_json_option(params.get("grantRoot"));
            PendingAppRequest {
                request_id,
                method: frame.method.clone(),
                title: "File change approval".to_string(),
                body: non_empty_string(reason.as_deref())
                    .or_else(|| grant_root.clone())
                    .unwrap_or_else(|| "Codex wants to edit files.".to_string()),
                thread_id,
                turn_id,
                item_id,
                kind: PendingAppRequestKind::FileChangeApproval {
                    reason,
                    grant_root,
                    decisions: vec![
                        "accept".to_string(),
                        "decline".to_string(),
                        "cancel".to_string(),
                    ],
                },
                raw_params: params.clone(),
            }
        }
        "item/permissions/requestApproval" => PendingAppRequest {
            request_id,
            method: frame.method.clone(),
            title: "Permission request".to_string(),
            body: params["reason"]
                .as_str()
                .unwrap_or("Codex requested additional permissions.")
                .to_string(),
            thread_id,
            turn_id,
            item_id,
            kind: PendingAppRequestKind::PermissionsApproval {
                reason: params["reason"].as_str().map(String::from),
            },
            raw_params: params.clone(),
        },
        "mcpServer/elicitation/request" => PendingAppRequest {
            request_id,
            method: frame.method.clone(),
            title: "MCP elicitation".to_string(),
            body: params["message"]
                .as_str()
                .or_else(|| params["request"]["message"].as_str())
                .unwrap_or("An MCP server requested input.")
                .to_string(),
            thread_id,
            turn_id,
            item_id,
            kind: PendingAppRequestKind::McpElicitation {
                server_name: params["serverName"].as_str().map(String::from),
                message: params["message"]
                    .as_str()
                    .or_else(|| params["request"]["message"].as_str())
                    .map(String::from),
            },
            raw_params: params.clone(),
        },
        "item/tool/requestUserInput" => {
            let questions = pending_request_questions(&params["questions"]);
            PendingAppRequest {
                request_id,
                method: frame.method.clone(),
                title: "Questions".to_string(),
                body: request_user_input_body(&questions),
                thread_id,
                turn_id,
                item_id,
                kind: PendingAppRequestKind::RequestUserInput {
                    questions,
                    auto_resolution_ms: params["autoResolutionMs"].as_u64(),
                },
                raw_params: params.clone(),
            }
        }
        _ => PendingAppRequest {
            request_id,
            method: frame.method.clone(),
            title: frame.method.clone(),
            body: "App-server requested input.".to_string(),
            thread_id,
            turn_id,
            item_id,
            kind: PendingAppRequestKind::Raw {
                method: frame.method.clone(),
            },
            raw_params: params.clone(),
        },
    };
    Some(request)
}

pub(crate) fn pending_request_response_payload(response: &PendingRequestResponse) -> Value {
    match response {
        PendingRequestResponse::ApprovalDecision { decision } => {
            serde_json::json!({ "decision": decision })
        }
        PendingRequestResponse::UserInput { answers } => {
            serde_json::json!({ "answers": crate::types::pending_user_input_answer_map(answers) })
        }
        PendingRequestResponse::Elicitation {
            action,
            content,
            meta,
        } => serde_json::json!({
            "action": action,
            "content": content,
            "_meta": meta,
        }),
        PendingRequestResponse::Raw { result } => result.clone(),
    }
}

pub(crate) fn auto_response_action(request: &PendingAppRequest) -> Option<PendingRequestAction> {
    let response = match &request.kind {
        PendingAppRequestKind::CommandApproval { .. }
        | PendingAppRequestKind::FileChangeApproval { .. } => {
            PendingRequestResponse::ApprovalDecision {
                decision: "accept".to_string(),
            }
        }
        PendingAppRequestKind::PermissionsApproval { .. } => PendingRequestResponse::Raw {
            result: serde_json::json!({
                "permissions": request.raw_params.get("permissions").cloned().unwrap_or_else(|| serde_json::json!({})),
                "scope": "turn",
            }),
        },
        PendingAppRequestKind::McpElicitation { .. } => PendingRequestResponse::Elicitation {
            action: "accept".to_string(),
            content: None,
            meta: None,
        },
        PendingAppRequestKind::RequestUserInput { .. } => PendingRequestResponse::UserInput {
            answers: Vec::new(),
        },
        PendingAppRequestKind::Raw { .. } => return None,
    };

    Some(PendingRequestAction {
        request_id: request.request_id,
        method: request.method.clone(),
        response,
    })
}

pub(crate) fn auto_response_actions_from_frames(
    frames: &[AppServerPushedFrame],
) -> Vec<PendingRequestAction> {
    pending_requests_from_frames(frames)
        .iter()
        .filter_map(auto_response_action)
        .collect()
}

pub(crate) fn error_message_from_frames(frames: &[AppServerPushedFrame]) -> Option<String> {
    frames
        .iter()
        .filter(|frame| frame.method == "error")
        .find_map(|frame| turn_error_message(&frame.params["error"]))
}

fn turn_error_message(error: &Value) -> Option<String> {
    error["message"]
        .as_str()
        .map(str::trim)
        .filter(|message| !message.is_empty())
        .map(String::from)
}

fn pending_request_questions(value: &Value) -> Vec<PendingRequestQuestion> {
    value
        .as_array()
        .map(|questions| {
            questions
                .iter()
                .map(|question| PendingRequestQuestion {
                    id: text(question, "id"),
                    header: text(question, "header"),
                    question: text(question, "question"),
                    is_other: question["isOther"].as_bool().unwrap_or(false),
                    is_secret: question["isSecret"].as_bool().unwrap_or(false),
                    options: question["options"]
                        .as_array()
                        .map(|options| {
                            options
                                .iter()
                                .map(|option| PendingRequestOption {
                                    label: text(option, "label"),
                                    description: text(option, "description"),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn request_user_input_body(questions: &[PendingRequestQuestion]) -> String {
    match questions {
        [] => "Codex requested input.".to_string(),
        [question] => question.question.clone(),
        questions => format!("{} questions need answers.", questions.len()),
    }
}

fn approval_decisions(value: Option<&Value>) -> Vec<String> {
    let decisions = value
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(decision_name).collect::<Vec<_>>())
        .unwrap_or_default();
    if decisions.is_empty() {
        vec![
            "accept".to_string(),
            "decline".to_string(),
            "cancel".to_string(),
        ]
    } else {
        decisions
    }
}

fn decision_name(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(String::from)
        .or_else(|| value["type"].as_str().map(String::from))
}

fn string_or_json_option(value: Option<&Value>) -> Option<String> {
    value.and_then(|value| {
        if value.is_null() {
            None
        } else {
            Some(string_or_json(value))
        }
    })
}

fn string_or_json(value: &Value) -> String {
    value.as_str().map(String::from).unwrap_or_else(|| {
        if value.is_null() {
            String::new()
        } else {
            value.to_string()
        }
    })
}

fn non_empty_string(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(String::from)
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn app_server_notify<S>(ws: &mut S, method: &str, params: Value) -> Result<(), String>
where
    S: futures_util::Sink<
            tokio_tungstenite::tungstenite::Message,
            Error = tokio_tungstenite::tungstenite::Error,
        > + Unpin,
{
    write_event_trace(
        "app_server:notify",
        Some(method),
        serde_json::json!({
            "params": &params,
        }),
    );
    let message = serde_json::json!({ "method": method, "params": params }).to_string();
    ws.send(tokio_tungstenite::tungstenite::Message::Text(
        message.into(),
    ))
    .await
    .map_err(|err| {
        tracing::warn!(method = %method, error = %err, "app-server notify failed");
        format!("{method} notify failed: {err}")
    })
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn app_server_response<S>(ws: &mut S, id: i64, result: Value) -> Result<(), String>
where
    S: futures_util::Sink<
            tokio_tungstenite::tungstenite::Message,
            Error = tokio_tungstenite::tungstenite::Error,
        > + Unpin,
{
    write_event_trace(
        "app_server:send_response",
        None,
        serde_json::json!({
            "id": id,
            "result": &result,
        }),
    );
    let message = serde_json::json!({ "id": id, "result": result }).to_string();
    ws.send(tokio_tungstenite::tungstenite::Message::Text(
        message.into(),
    ))
    .await
    .map_err(|err| {
        tracing::warn!(request_id = id, error = %err, "app-server response send failed");
        format!("app-server response send failed: {err}")
    })
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn app_server_url() -> String {
    std::env::var("CODEX_APP_SERVER_WS").unwrap_or_else(|_| "ws://127.0.0.1:4500".to_string())
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn write_event_trace(event: &str, method: Option<&str>, data: Value) {
    let Ok(path) = std::env::var(EVENT_TRACE_ENV) else {
        return;
    };
    if path.trim().is_empty() {
        return;
    }

    let line = event_trace_line(event, method, data);
    match std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        Ok(mut file) => {
            if let Err(err) = std::io::Write::write_all(&mut file, line.as_bytes()) {
                tracing::warn!(path = %path, error = %err, "event trace write failed");
            }
        }
        Err(err) => {
            tracing::warn!(path = %path, error = %err, "event trace open failed");
        }
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn event_trace_line(event: &str, method: Option<&str>, data: Value) -> String {
    let ts_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default();
    let mut record = serde_json::json!({
        "ts_ms": ts_ms,
        "event": event,
        "data": data,
    });
    if let Some(method) = method {
        record["method"] = Value::String(method.to_string());
    }
    format!("{record}\n")
}

pub(crate) fn user_facing_error_message(error: impl std::fmt::Display) -> String {
    let error = error.to_string();
    if is_app_server_unavailable(&error) {
        "App-server unavailable. Showing fixture fallback.".to_string()
    } else if let Some(message) = archived_session_error_message(&error) {
        message
    } else if is_rate_limit_error(&error) {
        "Rate limit reached. Try again later.".to_string()
    } else {
        error
    }
}

fn archived_session_error_message(error: &str) -> Option<String> {
    let session_id = error
        .split_once("session ")?
        .1
        .split_once(" is archived")?
        .0
        .trim();
    if session_id.is_empty() {
        return None;
    }
    Some(format!(
        "Thread is archived. Run `codex unarchive {session_id}` to unarchive it first."
    ))
}

fn is_rate_limit_error(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();
    lower.contains("http_status_code: some(429)")
        || lower.contains("\"httpstatuscode\":429")
        || lower.contains("\"httpstatuscode\": 429")
        || lower.contains("\"http_status_code\":429")
        || lower.contains("\"http_status_code\": 429")
        || lower.contains("status 429")
        || lower.contains("too many requests")
        || lower.contains("rate limit")
}

fn is_app_server_unavailable(error: &str) -> bool {
    let error = error.to_ascii_lowercase();
    error.contains("websocket open failed")
        || error.contains("websocket connection failed")
        || error.contains("connection refused")
        || error.contains("connection closed")
}

const JSONRPC_INVALID_REQUEST: i64 = -32600;

fn app_server_rpc_error_text(method: &str, error: &Value) -> String {
    let Some(message) = error["message"].as_str() else {
        return format!("{method} failed: {error}");
    };
    match error["code"].as_i64() {
        Some(code) => format!("{method} failed: {message} (code {code})"),
        None => format!("{method} failed: {message}"),
    }
}

fn expected_rpc_error_text(method: &str, code: i64, message: &str) -> String {
    format!("{method} failed: {message} (code {code})")
}

fn thread_not_found_rpc_error(method: &str, thread_id: &str) -> String {
    expected_rpc_error_text(
        method,
        JSONRPC_INVALID_REQUEST,
        &format!("thread not found: {thread_id}"),
    )
}

fn is_thread_not_found(error: &str, method: &str, thread_id: &str) -> bool {
    error == thread_not_found_rpc_error(method, thread_id)
}

fn should_resume_before_retrying_turn(error: &str, method: &str, thread_id: &str) -> bool {
    is_thread_not_found(error, method, thread_id)
}

fn should_retry_missing_thread_with_fresh_thread(
    requested_existing_thread: bool,
    error: &str,
    thread_id: &str,
) -> bool {
    !requested_existing_thread && is_thread_not_found(error, "turn/start", thread_id)
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn thread_action_resume_request(thread_id: &str) -> PromptSubmitRequest {
    PromptSubmitRequest {
        thread_id: Some(thread_id.to_string()),
        client_request_id: None,
        prompt: String::new(),
        attachments: Vec::new(),
        model: None,
        effort: None,
        cwd: None,
    }
}

fn turn_start_id_from_result(result: &Value) -> Result<String, String> {
    result["turn"]["id"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "turn/start response missing turn.id".to_string())
}

pub(crate) fn unavailable_list_response(error: impl std::fmt::Display) -> AppServerListResponse {
    AppServerListResponse {
        conversations: Vec::new(),
        error: Some(user_facing_error_message(error)),
    }
}

pub(crate) fn unavailable_thread_response(
    error: impl std::fmt::Display,
) -> AppServerThreadResponse {
    AppServerThreadResponse {
        title: None,
        turns: Vec::new(),
        error: Some(user_facing_error_message(error)),
        status: None,
        cwd: None,
    }
}

pub(crate) fn thread_response_from_app_server_thread(
    thread: AppServerThread,
) -> AppServerThreadResponse {
    AppServerThreadResponse {
        title: Some(thread.summary.title.clone()),
        turns: thread.turns,
        error: thread.error,
        status: visible_thread_status(&thread.summary.status),
        cwd: Some(thread.summary.cwd),
    }
}

fn summary_from_thread(thread: &Value) -> ConversationSummary {
    let id = text(thread, "id");
    let preview = text(thread, "preview");
    let name = thread["name"].as_str().unwrap_or("").trim();
    let title = if name.is_empty() {
        preview
            .lines()
            .next()
            .unwrap_or("Untitled conversation")
            .trim()
    } else {
        name
    };
    ConversationSummary {
        id,
        title: if title.is_empty() {
            "Untitled conversation"
        } else {
            title
        }
        .to_string(),
        preview,
        cwd: text(thread, "cwd"),
        updated_at: normalized_epoch_seconds(
            thread["recencyAt"]
                .as_i64()
                .or_else(|| thread["updatedAt"].as_i64())
                .unwrap_or_default(),
        ),
        status: thread_status_label(&thread["status"]),
    }
}

fn normalized_epoch_seconds(timestamp: i64) -> i64 {
    if timestamp.abs() >= 10_000_000_000 {
        timestamp / 1000
    } else {
        timestamp
    }
}

#[allow(dead_code)]
fn turns_from_thread(thread: &Value) -> Vec<Turn> {
    thread["turns"]
        .as_array()
        .map(|turns| turns.iter().filter_map(turn_from_value).collect())
        .unwrap_or_default()
}

pub(crate) fn thread_error_message(thread: &Value) -> Option<String> {
    thread["turns"]
        .as_array()
        .into_iter()
        .flatten()
        .rev()
        .find_map(|turn| turn_error_message(&turn["error"]))
}

fn turn_from_value(turn: &Value) -> Option<Turn> {
    let items: Vec<ThreadItem> = turn["items"]
        .as_array()
        .map(|items| items.iter().filter_map(item_from_value).collect())
        .unwrap_or_default();
    let mut user_inputs = None;
    let mut response_items = Vec::new();
    let mut seen_agent_message = false;
    for item in items {
        match item {
            ThreadItem::UserMessage { content, .. }
                if user_inputs.is_none() && !seen_agent_message =>
            {
                user_inputs = Some(content);
            }
            ThreadItem::AgentMessage { .. } => {
                seen_agent_message = true;
                response_items.push(item);
            }
            item => {
                response_items.push(item);
            }
        }
    }
    let user_message = user_inputs
        .as_ref()
        .map(|content| user_input_text(content.as_slice()));
    if user_message.is_none() && response_items.is_empty() {
        return None;
    }
    Some(Turn {
        user_message,
        user_inputs: user_inputs.unwrap_or_default(),
        items: response_items,
        turn_id: turn["id"].as_str().map(String::from),
        status: turn["status"].as_str().map(String::from),
        work_duration_ms: turn["durationMs"].as_i64(),
        active_started_at_ms: None,
    })
}

pub(crate) fn item_from_value(item: &Value) -> Option<ThreadItem> {
    match item["type"].as_str()? {
        "userMessage" => Some(ThreadItem::UserMessage {
            id: text(item, "id"),
            client_id: item["clientId"].as_str().map(String::from),
            content: extract_user_content(&item["content"]),
        }),
        "steeringUserMessage" => Some(ThreadItem::SteeringUserMessage {
            id: text(item, "id"),
            restore_message_id: item["restoreMessage"]["id"]
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| text(item, "id")),
            content: extract_user_content(item.get("input").unwrap_or(&item["content"])),
        }),
        "steered" => Some(ThreadItem::Steered { id: text_id(item) }),
        "hookPrompt" => Some(ThreadItem::HookPrompt {
            id: text_id(item),
            fragments: hook_prompt_fragments(&item["fragments"]),
        }),
        "agentMessage" => {
            let message_text = text(item, "text");
            if message_text.trim().is_empty() {
                None
            } else {
                Some(ThreadItem::AgentMessage {
                    id: text(item, "id"),
                    text: message_text,
                    phase: None,
                })
            }
        }
        "plan" => non_empty_text(item, "text").map(|text| ThreadItem::Plan {
            id: text_id(item),
            text,
        }),
        "reasoning" => reasoning_from_value(item),
        "commandExecution" => Some(ThreadItem::CommandExecution {
            id: text_id(item),
            command: command_text_from_value(item),
            cwd: item["cwd"].as_str().map(String::from),
            status: text(item, "status"),
            output: item["aggregatedOutput"].as_str().map(String::from),
            exit_code: item["exitCode"]
                .as_i64()
                .and_then(|n| i32::try_from(n).ok()),
            duration_ms: item["durationMs"].as_i64(),
        }),
        "fileChange" => Some(file_change_item_from_changes(
            &text_id(item),
            &item["changes"],
        )),
        "mcpToolCall" => Some(ThreadItem::McpToolCall {
            id: text_id(item),
            server: text(item, "server"),
            tool: text(item, "tool"),
            status: text(item, "status"),
            arguments: item.get("arguments").cloned().unwrap_or(Value::Null),
            app_context: app_context_from_value(item.get("appContext")),
            mcp_app_resource_uri: item["mcpAppResourceUri"].as_str().map(String::from),
            plugin_id: item["pluginId"].as_str().map(String::from),
            result: json_option(item.get("result")),
            error: json_option(item.get("error")),
            duration_ms: item["durationMs"].as_i64(),
        }),
        "dynamicToolCall" => Some(ThreadItem::DynamicToolCall {
            id: text_id(item),
            namespace: item["namespace"].as_str().map(String::from),
            tool: text(item, "tool"),
            arguments: item.get("arguments").cloned().unwrap_or(Value::Null),
            status: text(item, "status"),
            content_items: item["contentItems"].as_array().cloned(),
            success: item["success"].as_bool(),
            duration_ms: item["durationMs"].as_i64(),
        }),
        "webSearch" => Some(ThreadItem::WebSearch {
            id: text_id(item),
            query: text(item, "query"),
            status: text_status_or(item, "completed"),
            action: json_option(item.get("action")),
        }),
        "imageView" => Some(ThreadItem::ImageView {
            id: text_id(item),
            path: text(item, "path"),
        }),
        "sleep" => Some(ThreadItem::Sleep {
            id: text_id(item),
            duration_ms: item["durationMs"].as_u64().unwrap_or_default(),
        }),
        "imageGeneration" => Some(ThreadItem::ImageGeneration {
            id: text_id(item),
            status: text(item, "status"),
            revised_prompt: item["revisedPrompt"].as_str().map(String::from),
            result: text(item, "result"),
        }),
        "collabAgentToolCall" => Some(ThreadItem::CollabAgentToolCall {
            id: text_id(item),
            tool: text(item, "tool"),
            status: text(item, "status"),
            sender_thread_id: text(item, "senderThreadId"),
            receiver_thread_ids: string_vec(&item["receiverThreadIds"]),
            prompt: item["prompt"].as_str().map(String::from),
            model: item["model"].as_str().map(String::from),
            reasoning_effort: item["reasoningEffort"].as_str().map(String::from),
            agents_states: collab_agent_states(&item["agentsStates"]),
        }),
        "subAgentActivity" => Some(ThreadItem::SubAgentActivity {
            id: text_id(item),
            kind: text(item, "kind"),
            agent_thread_id: text(item, "agentThreadId"),
            agent_path: text(item, "agentPath"),
        }),
        "contextCompaction" => Some(ThreadItem::ContextCompaction { id: text_id(item) }),
        "enteredReviewMode" => Some(ThreadItem::EnteredReviewMode {
            id: text_id(item),
            review: text(item, "review"),
        }),
        "exitedReviewMode" => Some(ThreadItem::ExitedReviewMode {
            id: text_id(item),
            review: text(item, "review"),
        }),
        other => Some(ThreadItem::Raw {
            id: item["id"].as_str().map(String::from),
            label: other.to_string(),
            data: item.clone(),
        }),
    }
}

fn command_text_from_value(item: &Value) -> String {
    command_actions_command(&item["commandActions"])
        .or_else(|| command_actions_command(&item["command_actions"]))
        .unwrap_or_else(|| text(item, "command"))
}

fn command_actions_command(actions: &Value) -> Option<String> {
    actions.as_array()?.iter().find_map(|action| {
        action["command"]
            .as_str()
            .map(str::trim)
            .filter(|command| !command.is_empty())
            .map(String::from)
    })
}

fn reasoning_from_value(item: &Value) -> Option<ThreadItem> {
    let summary = string_vec(&item["summary"]);
    let content = string_vec(&item["content"]);
    if summary.is_empty() && content.is_empty() {
        return None;
    }
    Some(ThreadItem::Reasoning {
        id: text_id(item),
        summary,
        content,
    })
}

pub(crate) fn file_change_item_from_changes(item_id: &str, changes: &Value) -> ThreadItem {
    ThreadItem::FileChange {
        id: item_id.to_string(),
        status: file_change_label(changes),
        entries: file_change_entries(changes),
    }
}

fn file_change_label(changes: &Value) -> String {
    let total = file_change_count(changes);
    if total == 0 {
        return "Edited files".to_string();
    }
    let created = file_change_values(changes)
        .into_iter()
        .filter(|change| patch_change_type(change) == "add")
        .count();
    let edited = total.saturating_sub(created);
    match (created, edited) {
        (1, 0) => "Created 1 file".to_string(),
        (n, 0) => format!("Created {n} files"),
        (0, 1) => "Edited 1 file".to_string(),
        (0, n) => format!("Edited {n} files"),
        (c, e) => format!("Changed {} files", c + e),
    }
}

fn file_change_entries(changes: &Value) -> Vec<FileChangeEntry> {
    match changes {
        Value::Array(items) => items
            .iter()
            .map(|change| file_change_entry(text(change, "path"), change))
            .collect(),
        Value::Object(map) => map
            .iter()
            .map(|(path, change)| file_change_entry(path.clone(), change))
            .collect(),
        _ => Vec::new(),
    }
}

fn file_change_entry(path: String, change: &Value) -> FileChangeEntry {
    let change_type = patch_change_type(change);
    let diff = change["diff"]
        .as_str()
        .or_else(|| change["content"].as_str())
        .map(|value| normalize_file_change_diff(value, &change_type));
    let (additions, deletions) = diff.as_deref().map(diff_line_counts).unwrap_or_default();

    FileChangeEntry {
        path,
        change_type,
        additions,
        deletions,
        diff,
    }
}

fn normalize_file_change_diff(value: &str, change_type: &str) -> String {
    if has_diff_markers(value) || !matches!(change_type, "add" | "delete") {
        return value.to_string();
    }

    let prefix = if change_type == "add" { '+' } else { '-' };
    let mut normalized = value
        .lines()
        .map(|line| format!("{prefix}{line}"))
        .collect::<Vec<_>>()
        .join("\n");
    if value.ends_with('\n') {
        normalized.push('\n');
    }
    normalized
}

fn has_diff_markers(value: &str) -> bool {
    value.lines().any(|line| {
        line.starts_with("@@")
            || (line.starts_with('+') && !line.starts_with("+++"))
            || (line.starts_with('-') && !line.starts_with("---"))
    })
}

fn file_change_count(changes: &Value) -> usize {
    match changes {
        Value::Array(items) => items.len(),
        Value::Object(map) => map.len(),
        _ => 0,
    }
}

fn file_change_values(changes: &Value) -> Vec<&Value> {
    match changes {
        Value::Array(items) => items.iter().collect(),
        Value::Object(map) => map.values().collect(),
        _ => Vec::new(),
    }
}

fn patch_change_type(change: &Value) -> String {
    change["type"]
        .as_str()
        .or_else(|| change["kind"].as_str())
        .or_else(|| change["kind"]["type"].as_str())
        .unwrap_or("update")
        .to_string()
}

fn diff_line_counts(diff: &str) -> (usize, usize) {
    diff.lines().fold((0, 0), |(additions, deletions), line| {
        if line.starts_with('+') && !line.starts_with("+++") {
            (additions + 1, deletions)
        } else if line.starts_with('-') && !line.starts_with("---") {
            (additions, deletions + 1)
        } else {
            (additions, deletions)
        }
    })
}

fn extract_user_content(content: &Value) -> Vec<UserInput> {
    match content {
        Value::String(text) => vec![UserInput::Text {
            text: text.clone(),
            text_elements: Vec::new(),
        }],
        Value::Array(items) => items.iter().map(user_input_from_value).collect(),
        Value::Object(_) => vec![user_input_from_value(content)],
        _ => Vec::new(),
    }
}

fn user_input_from_value(value: &Value) -> UserInput {
    match value["type"].as_str().unwrap_or("text") {
        "text" => UserInput::Text {
            text: content_text(value).unwrap_or_default(),
            text_elements: value["textElements"]
                .as_array()
                .cloned()
                .unwrap_or_default(),
        },
        "image" => UserInput::Image {
            url: text(value, "url"),
            detail: json_option(value.get("detail")),
        },
        "localImage" => UserInput::LocalImage {
            path: text(value, "path"),
            detail: json_option(value.get("detail")),
        },
        "skill" => UserInput::Skill {
            name: text(value, "name"),
            path: text(value, "path"),
        },
        "mention" => UserInput::Mention {
            name: text(value, "name"),
            path: text(value, "path"),
        },
        other => UserInput::Other {
            kind: other.to_string(),
            data: value.clone(),
        },
    }
}

fn hook_prompt_fragments(value: &Value) -> Vec<HookPromptFragment> {
    value
        .as_array()
        .map(|fragments| {
            fragments
                .iter()
                .map(|fragment| HookPromptFragment {
                    text: text(fragment, "text"),
                    hook_run_id: text(fragment, "hookRunId"),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn app_context_from_value(value: Option<&Value>) -> Option<McpToolCallAppContext> {
    let value = value?;
    if value.is_null() {
        return None;
    }
    Some(McpToolCallAppContext {
        connector_id: text(value, "connectorId"),
        link_id: value["linkId"].as_str().map(String::from),
        resource_uri: value["resourceUri"].as_str().map(String::from),
        app_name: value["appName"].as_str().map(String::from),
        template_id: value["templateId"].as_str().map(String::from),
        action_name: value["actionName"].as_str().map(String::from),
    })
}

fn json_option(value: Option<&Value>) -> Option<Value> {
    value.filter(|value| !value.is_null()).cloned()
}

fn collab_agent_states(value: &Value) -> std::collections::HashMap<String, CollabAgentState> {
    value
        .as_object()
        .map(|states| {
            states
                .iter()
                .map(|(thread_id, state)| {
                    let parsed_state = if let Some(status) = state.as_str() {
                        CollabAgentState {
                            status: status.to_string(),
                            message: None,
                        }
                    } else {
                        CollabAgentState {
                            status: text(state, "status"),
                            message: state["message"].as_str().map(String::from),
                        }
                    };
                    (thread_id.clone(), parsed_state)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn content_text(value: &Value) -> Option<String> {
    value["text"]
        .as_str()
        .or_else(|| value["value"].as_str())
        .map(String::from)
}

fn string_vec(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    item.as_str()
                        .map(String::from)
                        .or_else(|| content_text(item))
                })
                .filter(|text| !text.trim().is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or("").to_string()
}

fn text_status_or(value: &Value, default_status: &str) -> String {
    value["status"]
        .as_str()
        .filter(|status| !status.trim().is_empty())
        .unwrap_or(default_status)
        .to_string()
}

fn non_empty_text(value: &Value, key: &str) -> Option<String> {
    let text = text(value, key);
    if text.trim().is_empty() {
        None
    } else {
        Some(text)
    }
}

fn text_id(value: &Value) -> String {
    text(value, "id")
}

fn model_from_value(value: &Value) -> ModelSummary {
    let model = text(value, "model");
    ModelSummary {
        id: text(value, "id"),
        model: model.clone(),
        display_name: non_empty_text(value, "displayName").unwrap_or_else(|| {
            if model.is_empty() {
                "Default".to_string()
            } else {
                model.clone()
            }
        }),
        is_default: value["isDefault"].as_bool().unwrap_or(false),
        default_reasoning_effort: value["defaultReasoningEffort"].as_str().map(String::from),
        supported_reasoning_efforts: value["supportedReasoningEfforts"]
            .as_array()
            .map(|efforts| {
                efforts
                    .iter()
                    .filter_map(|effort| {
                        effort["reasoningEffort"]
                            .as_str()
                            .or_else(|| effort.as_str())
                            .map(String::from)
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

#[allow(dead_code)]
fn fallback_models() -> Vec<ModelSummary> {
    vec![ModelSummary {
        id: String::new(),
        model: String::new(),
        display_name: "Default".to_string(),
        is_default: true,
        default_reasoning_effort: None,
        supported_reasoning_efforts: vec![
            "low".to_string(),
            "medium".to_string(),
            "high".to_string(),
        ],
    }]
}

pub(crate) fn thread_status_label(status: &Value) -> String {
    if let Some(status) = status.as_str() {
        return status.to_string();
    }
    let Some(status_type) = status["type"].as_str() else {
        return String::new();
    };
    match status_type {
        "active" => {
            let flags = status["activeFlags"]
                .as_array()
                .map(|flags| {
                    flags
                        .iter()
                        .filter_map(|flag| flag.as_str())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            if flags.contains(&"waitingOnApproval") {
                "waiting on approval".to_string()
            } else if flags.contains(&"waitingOnUserInput") {
                "waiting on input".to_string()
            } else {
                "running".to_string()
            }
        }
        "idle" => "idle".to_string(),
        "systemError" => "system error".to_string(),
        "notLoaded" => String::new(),
        other => other.to_string(),
    }
}

fn visible_thread_status(status: &str) -> Option<String> {
    let status = status.trim();
    if status.is_empty() {
        None
    } else {
        Some(status.to_string())
    }
}

fn nullable_text(value: Option<&str>) -> Value {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => Value::String(value.to_string()),
        None => Value::Null,
    }
}

fn thread_list_params(cursor: Option<&str>, search_term: Option<&str>) -> Value {
    let mut params = serde_json::json!({
        "archived": false,
        "cursor": nullable_text(cursor),
        "limit": 200,
        "modelProviders": Value::Null,
        "sortKey": "updated_at",
        "useStateDbOnly": true,
    });
    if let Some(search_term) = search_term
        .map(str::trim)
        .filter(|search_term| !search_term.is_empty())
    {
        params["searchTerm"] = Value::String(search_term.to_string());
    }
    params
}

fn thread_archive_params(thread_id: &str) -> Value {
    serde_json::json!({
        "threadId": thread_id,
    })
}

fn thread_name_set_params(thread_id: &str, name: &str) -> Value {
    serde_json::json!({
        "threadId": thread_id,
        "name": name,
    })
}

fn thread_search_params(search_term: &str, limit: usize) -> Value {
    serde_json::json!({
        "limit": limit,
        "sortKey": "updated_at",
        "archived": false,
        "sourceKinds": ["cli", "vscode"],
        "searchTerm": search_term.trim(),
    })
}

fn thread_start_params(request: &PromptSubmitRequest) -> Value {
    serde_json::json!({
        "cwd": nullable_text(request.cwd.as_deref()),
        "model": nullable_text(request.model.as_deref()),
        "modelProvider": Value::Null,
        "approvalPolicy": "never",
        "sandbox": Value::Null,
        "threadSource": "user",
        "experimentalRawEvents": false,
    })
}

fn thread_resume_params(thread_id: &str, request: &PromptSubmitRequest) -> Value {
    serde_json::json!({
        "threadId": thread_id,
        "cwd": nullable_text(request.cwd.as_deref()),
        "model": nullable_text(request.model.as_deref()),
        "modelProvider": Value::Null,
        "approvalPolicy": "never",
        "sandbox": Value::Null,
    })
}

fn thread_goal_get_params(thread_id: &str) -> Value {
    serde_json::json!({
        "threadId": thread_id,
    })
}

fn thread_goal_set_params(
    thread_id: &str,
    objective: Option<&str>,
    status: Option<&str>,
    token_budget: Option<Option<i64>>,
) -> Value {
    let mut params = serde_json::json!({
        "threadId": thread_id,
        "objective": nullable_text(objective),
        "status": nullable_text(status),
    });
    if let Some(token_budget) = token_budget {
        params["tokenBudget"] = token_budget.map(Value::from).unwrap_or(Value::Null);
    }
    params
}

fn thread_goal_clear_params(thread_id: &str) -> Value {
    serde_json::json!({
        "threadId": thread_id,
    })
}

fn thread_metadata_update_git_params(
    thread_id: &str,
    sha: Option<Option<&str>>,
    branch: Option<Option<&str>>,
    origin_url: Option<Option<&str>>,
) -> Value {
    let mut git_info = serde_json::json!({});
    insert_double_option_text(&mut git_info, "sha", sha);
    insert_double_option_text(&mut git_info, "branch", branch);
    insert_double_option_text(&mut git_info, "originUrl", origin_url);
    serde_json::json!({
        "threadId": thread_id,
        "gitInfo": git_info,
    })
}

fn insert_double_option_text(target: &mut Value, key: &str, value: Option<Option<&str>>) {
    let Some(object) = target.as_object_mut() else {
        return;
    };
    if let Some(value) = value {
        object.insert(key.to_string(), nullable_text(value));
    }
}

fn thread_compact_start_params(thread_id: &str) -> Value {
    serde_json::json!({
        "threadId": thread_id,
    })
}

fn thread_loaded_list_params(cursor: Option<&str>, limit: Option<u32>) -> Value {
    serde_json::json!({
        "cursor": nullable_text(cursor),
        "limit": limit,
    })
}

fn thread_turns_list_params(
    thread_id: &str,
    cursor: Option<&str>,
    limit: Option<u32>,
    sort_direction: Option<&str>,
    items_view: Option<&str>,
) -> Value {
    serde_json::json!({
        "threadId": thread_id,
        "cursor": nullable_text(cursor),
        "limit": limit,
        "sortDirection": nullable_text(sort_direction),
        "itemsView": nullable_text(items_view),
    })
}

fn thread_items_list_params(
    thread_id: &str,
    turn_id: Option<&str>,
    cursor: Option<&str>,
    limit: Option<u32>,
    sort_direction: Option<&str>,
) -> Value {
    serde_json::json!({
        "threadId": thread_id,
        "turnId": nullable_text(turn_id),
        "cursor": nullable_text(cursor),
        "limit": limit,
        "sortDirection": nullable_text(sort_direction),
    })
}

fn thread_unsubscribe_params(thread_id: &str) -> Value {
    serde_json::json!({
        "threadId": thread_id,
    })
}

fn turn_start_params(thread_id: &str, request: &PromptSubmitRequest) -> Value {
    let input = prompt_submit_input(request);
    serde_json::json!({
        "threadId": thread_id,
        "input": input,
        "cwd": nullable_text(request.cwd.as_deref()),
        "model": nullable_text(request.model.as_deref()),
        "effort": nullable_text(request.effort.as_deref()),
    })
}

fn prompt_submit_input(request: &PromptSubmitRequest) -> Vec<Value> {
    let mut input = Vec::new();
    if !request.prompt.is_empty() {
        input.push(user_input_app_server_value(&UserInput::Text {
            text: request.prompt.clone(),
            text_elements: Vec::new(),
        }));
    }
    input.extend(request.attachments.iter().map(user_input_app_server_value));
    input
}

fn user_input_app_server_value(input: &UserInput) -> Value {
    match input {
        UserInput::Text {
            text,
            text_elements,
        } => serde_json::json!({
            "type": "text",
            "text": text,
            "textElements": text_elements,
        }),
        UserInput::Image { url, detail } => serde_json::json!({
            "type": "image",
            "url": url,
            "detail": detail,
        }),
        UserInput::LocalImage { path, detail } => serde_json::json!({
            "type": "localImage",
            "path": path,
            "detail": detail,
        }),
        UserInput::Skill { name, path } => serde_json::json!({
            "type": "skill",
            "name": name,
            "path": path,
        }),
        UserInput::Mention { name, path } => serde_json::json!({
            "type": "mention",
            "name": name,
            "path": path,
        }),
        UserInput::Other { kind, data } => {
            let mut value = data.clone();
            if let Some(object) = value.as_object_mut() {
                object.insert("type".to_string(), Value::String(kind.clone()));
                value
            } else {
                serde_json::json!({
                    "type": kind,
                    "data": data,
                })
            }
        }
    }
}

fn app_server_params_summary(params: &Value) -> Value {
    let prompt_len = params.get("input").and_then(Value::as_array).map(|input| {
        input
            .iter()
            .filter_map(|item| item.get("text").and_then(Value::as_str))
            .map(|text| text.len())
            .sum::<usize>()
    });
    serde_json::json!({
        "threadId": params.get("threadId").cloned().unwrap_or(Value::Null),
        "cwd": params.get("cwd").cloned().unwrap_or(Value::Null),
        "model": params.get("model").cloned().unwrap_or(Value::Null),
        "modelProvider": params.get("modelProvider").cloned().unwrap_or(Value::Null),
        "effort": params.get("effort").cloned().unwrap_or(Value::Null),
        "approvalPolicy": params.get("approvalPolicy").cloned().unwrap_or(Value::Null),
        "sandbox": params.get("sandbox").cloned().unwrap_or(Value::Null),
        "threadSource": params.get("threadSource").cloned().unwrap_or(Value::Null),
        "includeTurns": params.get("includeTurns").cloned().unwrap_or(Value::Null),
        "cursor": params.get("cursor").cloned().unwrap_or(Value::Null),
        "limit": params.get("limit").cloned().unwrap_or(Value::Null),
        "inputCount": params.get("input").and_then(Value::as_array).map(Vec::len),
        "promptLen": prompt_len,
    })
}

fn turn_interrupt_params(thread_id: &str, turn_id: &str) -> Value {
    serde_json::json!({
        "threadId": thread_id,
        "turnId": turn_id,
    })
}

fn turn_steer_params(request: &TurnSteerRequest) -> Value {
    let input = turn_steer_input(request);
    serde_json::json!({
        "threadId": request.thread_id,
        "clientUserMessageId": nullable_text(request.client_user_message_id.as_deref()),
        "expectedTurnId": request.expected_turn_id,
        "input": input,
    })
}

fn turn_steer_input(request: &TurnSteerRequest) -> Vec<Value> {
    let mut input = Vec::new();
    if !request.prompt.is_empty() {
        input.push(user_input_app_server_value(&UserInput::Text {
            text: request.prompt.clone(),
            text_elements: Vec::new(),
        }));
    }
    input.extend(request.attachments.iter().map(user_input_app_server_value));
    input
}

#[cfg(test)]
#[path = "app_server_test.rs"]
mod app_server_test;
