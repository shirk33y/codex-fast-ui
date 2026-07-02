use crate::types::{ConversationSummary, FileChangeEntry, ModelSummary, ThreadItem, Turn};
use dioxus::prelude::*;
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppServerThread {
    pub summary: ConversationSummary,
    pub turns: Vec<Turn>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppServerListResponse {
    pub conversations: Vec<ConversationSummary>,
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
    pub prompt: String,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub cwd: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptSubmitResponse {
    pub thread_id: Option<String>,
    pub turn_id: Option<String>,
    pub error: Option<String>,
}

#[server]
pub async fn list_threads() -> ServerFnResult<AppServerListResponse> {
    match list_threads_via_app_server().await {
        Ok(conversations) => Ok(AppServerListResponse {
            conversations,
            error: None,
        }),
        Err(err) if is_app_server_unavailable(&err) => Ok(unavailable_list_response(err)),
        Err(err) => Err(ServerFnError::new(err)),
    }
}

#[server]
pub async fn read_thread(thread_id: String) -> ServerFnResult<AppServerThreadResponse> {
    match read_thread_via_app_server(&thread_id).await {
        Ok(thread) => Ok(AppServerThreadResponse {
            title: Some(thread.summary.title.clone()),
            turns: thread.turns,
            error: None,
            status: Some(thread.summary.status),
            cwd: Some(thread.summary.cwd),
        }),
        Err(err) if is_app_server_unavailable(&err) => Ok(unavailable_thread_response(err)),
        Err(err) => Err(ServerFnError::new(err)),
    }
}

#[server]
pub async fn list_models() -> ServerFnResult<AppServerModelListResponse> {
    match list_models_via_app_server().await {
        Ok(models) => Ok(AppServerModelListResponse {
            models,
            error: None,
        }),
        Err(err) if is_app_server_unavailable(&err) => Ok(AppServerModelListResponse {
            models: fallback_models(),
            error: Some(user_facing_error_message(err)),
        }),
        Err(err) => Ok(AppServerModelListResponse {
            models: fallback_models(),
            error: Some(err),
        }),
    }
}

#[server]
pub async fn submit_prompt(request: PromptSubmitRequest) -> ServerFnResult<PromptSubmitResponse> {
    let prompt = request.prompt.trim();
    if prompt.is_empty() {
        return Ok(PromptSubmitResponse {
            thread_id: request.thread_id,
            turn_id: None,
            error: Some("Prompt is empty.".to_string()),
        });
    }

    match submit_prompt_via_app_server(request).await {
        Ok(response) => Ok(response),
        Err(err) => Ok(PromptSubmitResponse {
            thread_id: None,
            turn_id: None,
            error: Some(user_facing_error_message(err)),
        }),
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn list_threads_via_app_server() -> Result<Vec<ConversationSummary>, String> {
    let mut client = AppServerClient::connect(&app_server_url()).await?;
    let mut conversations = Vec::new();
    let mut cursor = None::<String>;
    let mut seen_cursors = std::collections::BTreeSet::new();
    loop {
        let result = client
            .request(
                "thread/list",
                serde_json::json!({
                    "archived": false,
                    "cursor": cursor,
                    "limit": 200,
                    "modelProviders": null,
                    "sortKey": "updated_at",
                }),
            )
            .await?;
        if let Some(threads) = result["data"].as_array() {
            conversations.extend(threads.iter().map(summary_from_thread));
        }
        cursor = result
            .get("nextCursor")
            .and_then(|value| value.as_str())
            .map(str::to_owned);
        if let Some(next_cursor) = &cursor {
            if !seen_cursors.insert(next_cursor.clone()) {
                return Err("thread/list repeated a cursor".to_string());
            }
        } else {
            break;
        }
    }
    Ok(conversations)
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn read_thread_via_app_server(thread_id: &str) -> Result<AppServerThread, String> {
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
    Ok(AppServerThread {
        summary: summary_from_thread(thread),
        turns: turns_from_thread(thread),
    })
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn list_models_via_app_server() -> Result<Vec<ModelSummary>, String> {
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
        Ok(fallback_models())
    } else {
        Ok(models)
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn submit_prompt_via_app_server(
    request: PromptSubmitRequest,
) -> Result<PromptSubmitResponse, String> {
    let mut client = AppServerClient::connect(&app_server_url()).await?;
    let thread_id = match request
        .thread_id
        .as_deref()
        .filter(|id| !id.trim().is_empty())
    {
        Some(thread_id) => thread_id.to_string(),
        None => {
            let result = client
                .request("thread/start", thread_start_params(&request))
                .await?;
            result["thread"]["id"]
                .as_str()
                .ok_or_else(|| "thread/start returned no thread id".to_string())?
                .to_string()
        }
    };

    let result = client
        .request("turn/start", turn_start_params(&thread_id, &request))
        .await?;
    Ok(PromptSubmitResponse {
        thread_id: Some(thread_id),
        turn_id: result["turn"]["id"].as_str().map(String::from),
        error: None,
    })
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
type AppServerWs =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
struct AppServerClient {
    ws: AppServerWs,
    next_id: i64,
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
impl AppServerClient {
    async fn connect(url: &str) -> Result<Self, String> {
        let (ws, _) = tokio_tungstenite::connect_async(url)
            .await
            .map_err(|err| format!("WebSocket open failed: {err}"))?;
        let mut client = Self { ws, next_id: 1 };
        client.initialize().await?;
        Ok(client)
    }

    async fn initialize(&mut self) -> Result<(), String> {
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
        self.request_raw(method, params).await
    }

    async fn request_raw(&mut self, method: &str, params: Value) -> Result<Value, String> {
        app_server_round_trip(&mut self.ws, &mut self.next_id, method, params).await
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn app_server_round_trip<S>(
    ws: &mut S,
    next_id: &mut i64,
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
    .map_err(|err| format!("{method} send failed: {err}"))?;
    loop {
        let Some(frame) = ws.next().await else {
            return Err(format!("{method} response stream closed"));
        };
        let frame = frame.map_err(|err| format!("{method} receive failed: {err}"))?;
        let tokio_tungstenite::tungstenite::Message::Text(raw) = frame else {
            continue;
        };
        let response: Value = serde_json::from_str(&raw)
            .map_err(|err| format!("{method} returned invalid JSON: {err}"))?;
        if response["id"].as_i64() != Some(id) {
            continue;
        }
        if let Some(error) = response.get("error") {
            return Err(error["message"]
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| format!("{method} failed: {error}")));
        }
        return Ok(response.get("result").cloned().unwrap_or(Value::Null));
    }
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
async fn app_server_notify<S>(ws: &mut S, method: &str, params: Value) -> Result<(), String>
where
    S: futures_util::Sink<
            tokio_tungstenite::tungstenite::Message,
            Error = tokio_tungstenite::tungstenite::Error,
        > + Unpin,
{
    let message = serde_json::json!({ "method": method, "params": params }).to_string();
    ws.send(tokio_tungstenite::tungstenite::Message::Text(
        message.into(),
    ))
    .await
    .map_err(|err| format!("{method} notify failed: {err}"))
}

#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
fn app_server_url() -> String {
    std::env::var("CODEX_APP_SERVER_WS").unwrap_or_else(|_| "ws://127.0.0.1:4500".to_string())
}

pub(crate) fn user_facing_error_message(error: impl std::fmt::Display) -> String {
    let error = error.to_string();
    if is_app_server_unavailable(&error) {
        "App-server unavailable. Showing fixture fallback.".to_string()
    } else {
        error
    }
}

fn is_app_server_unavailable(error: &str) -> bool {
    let error = error.to_ascii_lowercase();
    error.contains("websocket open failed")
        || error.contains("websocket connection failed")
        || error.contains("connection refused")
        || error.contains("connection closed")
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
        updated_at: thread["recencyAt"]
            .as_i64()
            .or_else(|| thread["updatedAt"].as_i64())
            .unwrap_or_default(),
        status: thread_status_label(&thread["status"]),
    }
}

fn turns_from_thread(thread: &Value) -> Vec<Turn> {
    thread["turns"]
        .as_array()
        .map(|turns| turns.iter().filter_map(turn_from_value).collect())
        .unwrap_or_default()
}

fn turn_from_value(turn: &Value) -> Option<Turn> {
    let items: Vec<ThreadItem> = turn["items"]
        .as_array()
        .map(|items| items.iter().filter_map(item_from_value).collect())
        .unwrap_or_default();
    let user_message = items.iter().find_map(|item| {
        if let ThreadItem::UserMessage { text, .. } = item {
            Some(text.clone())
        } else {
            None
        }
    });
    let response_items = items
        .into_iter()
        .filter(|item| !matches!(item, ThreadItem::UserMessage { .. }))
        .collect::<Vec<_>>();
    if user_message.is_none() && response_items.is_empty() {
        return None;
    }
    Some(Turn {
        user_message,
        items: response_items,
        turn_id: turn["id"].as_str().map(String::from),
        work_duration_ms: turn["durationMs"].as_i64(),
    })
}

fn item_from_value(item: &Value) -> Option<ThreadItem> {
    match item["type"].as_str()? {
        "userMessage" => Some(ThreadItem::UserMessage {
            id: text(item, "id"),
            text: extract_user_content(&item["content"]),
        }),
        "hookPrompt" => None,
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
            command: text(item, "command"),
            cwd: item["cwd"].as_str().map(String::from),
            status: text(item, "status"),
            output: item["aggregatedOutput"].as_str().map(String::from),
            exit_code: item["exitCode"]
                .as_i64()
                .and_then(|n| i32::try_from(n).ok()),
            duration_ms: item["durationMs"].as_i64(),
        }),
        "fileChange" => Some(ThreadItem::FileChange {
            id: text_id(item),
            status: file_change_label(&item["changes"]),
            entries: file_change_entries(&item["changes"]),
        }),
        "mcpToolCall" => Some(ThreadItem::McpToolCall {
            id: text_id(item),
            server: text(item, "server"),
            tool: text(item, "tool"),
            status: text(item, "status"),
            result: item["result"].as_str().map(String::from),
            error: item["error"].as_str().map(String::from),
            duration_ms: item["durationMs"].as_i64(),
        }),
        "dynamicToolCall" => Some(ThreadItem::DynamicToolCall {
            id: text_id(item),
            namespace: item["namespace"].as_str().map(String::from),
            tool: text(item, "tool").replace('_', " "),
            status: text(item, "status"),
            success: item["success"].as_bool(),
            duration_ms: item["durationMs"].as_i64(),
        }),
        "webSearch" => Some(ThreadItem::WebSearch {
            id: text_id(item),
            query: text(item, "query"),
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
        }),
        "subAgentActivity" => Some(ThreadItem::SubAgentActivity {
            id: text_id(item),
            kind: text(item, "kind"),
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

fn file_change_label(changes: &Value) -> String {
    let Some(map) = changes.as_object() else {
        return "Edited files".to_string();
    };
    let created = map
        .values()
        .filter(|change| change["type"].as_str() == Some("add"))
        .count();
    let edited = map.len().saturating_sub(created);
    match (created, edited) {
        (1, 0) => "Created 1 file".to_string(),
        (n, 0) => format!("Created {n} files"),
        (0, 1) => "Edited 1 file".to_string(),
        (0, n) => format!("Edited {n} files"),
        (c, e) => format!("Changed {} files", c + e),
    }
}

fn file_change_entries(changes: &Value) -> Vec<FileChangeEntry> {
    let Some(map) = changes.as_object() else {
        return Vec::new();
    };
    map.iter()
        .map(|(path, change)| FileChangeEntry {
            path: path.clone(),
            change_type: text(change, "type"),
            additions: change["content"]
                .as_str()
                .map(str::lines)
                .map(Iterator::count)
                .unwrap_or(0),
            deletions: 0,
        })
        .collect()
}

fn extract_user_content(content: &Value) -> String {
    match content {
        Value::String(text) => text.clone(),
        Value::Array(items) => items
            .iter()
            .filter_map(content_text)
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Object(_) => content_text(content).unwrap_or_default(),
        _ => String::new(),
    }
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

fn thread_status_label(status: &Value) -> String {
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
        "notLoaded" => "not loaded".to_string(),
        other => other.to_string(),
    }
}

fn nullable_text(value: Option<&str>) -> Value {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => Value::String(value.to_string()),
        None => Value::Null,
    }
}

fn thread_start_params(request: &PromptSubmitRequest) -> Value {
    serde_json::json!({
        "cwd": nullable_text(request.cwd.as_deref()),
        "model": nullable_text(request.model.as_deref()),
        "modelProvider": Value::Null,
        "approvalPolicy": Value::Null,
        "sandbox": Value::Null,
        "experimentalRawEvents": false,
    })
}

fn turn_start_params(thread_id: &str, request: &PromptSubmitRequest) -> Value {
    serde_json::json!({
        "threadId": thread_id,
        "input": [{
            "type": "text",
            "text": request.prompt.trim(),
        }],
        "cwd": nullable_text(request.cwd.as_deref()),
        "model": nullable_text(request.model.as_deref()),
        "effort": nullable_text(request.effort.as_deref()),
    })
}

#[cfg(test)]
#[path = "app_server_test.rs"]
mod app_server_test;
