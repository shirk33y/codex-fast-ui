use crate::types::{ConversationSummary, FileChangeEntry, ThreadItem, Turn};
#[cfg(not(target_arch = "wasm32"))]
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::OnceLock;

#[cfg(not(target_arch = "wasm32"))]
use tokio::runtime::Runtime;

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
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn list_threads() -> Result<AppServerListResponse, String> {
    match list_threads_via_app_server() {
        Ok(conversations) => Ok(AppServerListResponse {
            conversations,
            error: None,
        }),
        Err(err) if is_app_server_unavailable(&err) => Ok(unavailable_list_response(err)),
        Err(err) => Err(err.to_string()),
    }
}

#[cfg(target_arch = "wasm32")]
pub async fn list_threads() -> Result<AppServerListResponse, String> {
    Ok(unavailable_list_response(
        "App-server unavailable. Showing fixture fallback.",
    ))
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn read_thread(thread_id: String) -> Result<AppServerThreadResponse, String> {
    match read_thread_via_app_server(&thread_id) {
        Ok(thread) => Ok(AppServerThreadResponse {
            title: Some(thread.summary.title),
            turns: thread.turns,
            error: None,
        }),
        Err(err) if is_app_server_unavailable(&err) => Ok(unavailable_thread_response(err)),
        Err(err) => Err(err.to_string()),
    }
}

#[cfg(target_arch = "wasm32")]
pub async fn read_thread(_thread_id: String) -> Result<AppServerThreadResponse, String> {
    Ok(unavailable_thread_response(
        "App-server unavailable. Showing fixture fallback.",
    ))
}

#[cfg(not(target_arch = "wasm32"))]
fn list_threads_via_app_server() -> Result<Vec<ConversationSummary>, String> {
    app_server_runtime().block_on(async {
        let mut client = AppServerClient::connect(&app_server_url()).await?;
        client.initialize().await?;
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
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn read_thread_via_app_server(thread_id: &str) -> Result<AppServerThread, String> {
    app_server_runtime().block_on(async move {
        let mut client = AppServerClient::connect(&app_server_url()).await?;
        client.initialize().await?;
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
    })
}

#[cfg(not(target_arch = "wasm32"))]
struct AppServerClient;

#[cfg(not(target_arch = "wasm32"))]
impl AppServerClient {
    async fn connect(url: &str) -> Result<Self, String> {
        let _ = url;
        Ok(Self)
    }

    async fn initialize(&mut self) -> Result<(), String> {
        Ok(())
    }

    async fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let (mut ws, _) = tokio_tungstenite::connect_async(app_server_url())
            .await
            .map_err(|err| format!("WebSocket open failed: {err}"))?;
        let mut next_id = 1_i64;
        app_server_round_trip(
            &mut ws,
            &mut next_id,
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
        app_server_notify(&mut ws, "initialized", serde_json::json!({})).await?;
        app_server_round_trip(&mut ws, &mut next_id, method, params).await
    }
}

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(not(target_arch = "wasm32"))]
fn app_server_url() -> String {
    std::env::var("CODEX_APP_SERVER_WS").unwrap_or_else(|_| "ws://127.0.0.1:4500".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn app_server_runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| Runtime::new().expect("failed to initialize app-server runtime"))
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
        status: thread["status"].as_str().unwrap_or("").to_string(),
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

#[cfg(test)]
#[path = "app_server_test.rs"]
mod app_server_test;
