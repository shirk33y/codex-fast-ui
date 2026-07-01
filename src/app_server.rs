use crate::types::{ConversationSummary, Turn};
#[cfg(target_arch = "wasm32")]
use crate::types::{FileChangeEntry, ThreadItem};
#[cfg(target_arch = "wasm32")]
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct AppServerThread {
    pub summary: ConversationSummary,
    pub turns: Vec<Turn>,
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn list_threads() -> Result<Vec<ConversationSummary>, String> {
    Err("App-server WebSocket is only available in the browser build.".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn read_thread(_thread_id: &str) -> Result<AppServerThread, String> {
    Err("App-server WebSocket is only available in the browser build.".to_string())
}

#[cfg(target_arch = "wasm32")]
pub async fn list_threads() -> Result<Vec<ConversationSummary>, String> {
    let mut client = BrowserRpcClient::connect(&app_server_url()).await?;
    client.initialize().await?;
    let result = client
        .request(
            "thread/list",
            serde_json::json!({
                "limit": 120,
                "sortKey": "recency_at",
                "sortDirection": "desc",
                "useStateDbOnly": true,
            }),
        )
        .await?;
    Ok(result["data"]
        .as_array()
        .map(|threads| threads.iter().map(summary_from_thread).collect())
        .unwrap_or_default())
}

#[cfg(target_arch = "wasm32")]
pub async fn read_thread(thread_id: &str) -> Result<AppServerThread, String> {
    let mut client = BrowserRpcClient::connect(&app_server_url()).await?;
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
}

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
fn turns_from_thread(thread: &Value) -> Vec<Turn> {
    thread["turns"]
        .as_array()
        .map(|turns| turns.iter().filter_map(turn_from_value).collect())
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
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
                    phase: item["phase"].as_str().map(String::from),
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

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
fn content_text(value: &Value) -> Option<String> {
    value["text"]
        .as_str()
        .or_else(|| value["value"].as_str())
        .map(String::from)
}

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or("").to_string()
}

#[cfg(target_arch = "wasm32")]
fn non_empty_text(value: &Value, key: &str) -> Option<String> {
    let text = text(value, key);
    if text.trim().is_empty() {
        None
    } else {
        Some(text)
    }
}

#[cfg(target_arch = "wasm32")]
fn text_id(value: &Value) -> String {
    text(value, "id")
}

#[cfg(target_arch = "wasm32")]
fn app_server_url() -> String {
    let Some(window) = web_sys::window() else {
        return "ws://127.0.0.1:4500".to_string();
    };
    let Ok(location) = window.location().href() else {
        return "ws://127.0.0.1:4500".to_string();
    };
    let Ok(url) = web_sys::Url::new(&location) else {
        return "ws://127.0.0.1:4500".to_string();
    };
    url.search_params()
        .get("codex_ws")
        .unwrap_or_else(|| "ws://127.0.0.1:4500".to_string())
}

#[cfg(target_arch = "wasm32")]
struct BrowserRpcClient {
    ws: web_sys::WebSocket,
    next_id: i64,
}

#[cfg(target_arch = "wasm32")]
impl BrowserRpcClient {
    async fn connect(url: &str) -> Result<Self, String> {
        use wasm_bindgen::{closure::Closure, JsCast};
        use wasm_bindgen_futures::JsFuture;

        let ws = web_sys::WebSocket::new(url)
            .map_err(|err| format!("WebSocket open failed: {err:?}"))?;
        let promise = js_sys::Promise::new(&mut |resolve, reject| {
            let onopen =
                Closure::<dyn FnMut(web_sys::Event)>::once(move |_event: web_sys::Event| {
                    let _ = resolve.call0(&wasm_bindgen::JsValue::NULL);
                });
            let onerror =
                Closure::<dyn FnMut(web_sys::Event)>::once(move |_event: web_sys::Event| {
                    let _ = reject.call1(
                        &wasm_bindgen::JsValue::NULL,
                        &wasm_bindgen::JsValue::from_str("WebSocket connection failed"),
                    );
                });
            ws.set_onopen(Some(onopen.as_ref().unchecked_ref()));
            ws.set_onerror(Some(onerror.as_ref().unchecked_ref()));
            onopen.forget();
            onerror.forget();
        });
        JsFuture::from(promise)
            .await
            .map_err(|err| format!("App-server unavailable at {url}: {err:?}"))?;
        Ok(Self { ws, next_id: 1 })
    }

    async fn initialize(&mut self) -> Result<(), String> {
        self.request(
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
        self.notify("initialized", serde_json::json!({}))
    }

    async fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        use wasm_bindgen::{closure::Closure, JsCast};
        use wasm_bindgen_futures::JsFuture;

        let id = self.next_id;
        self.next_id += 1;
        let message = serde_json::json!({
            "id": id,
            "method": method,
            "params": params,
        })
        .to_string();
        let ws = self.ws.clone();
        let promise = js_sys::Promise::new(&mut |resolve, reject| {
            let reject_on_error = reject.clone();
            let onmessage = Closure::<dyn FnMut(web_sys::MessageEvent)>::once(
                move |event: web_sys::MessageEvent| {
                    let text = event.data().as_string().unwrap_or_default();
                    let _ = resolve.call1(
                        &wasm_bindgen::JsValue::NULL,
                        &wasm_bindgen::JsValue::from_str(&text),
                    );
                },
            );
            let onerror =
                Closure::<dyn FnMut(web_sys::Event)>::once(move |_event: web_sys::Event| {
                    let _ = reject_on_error.call1(
                        &wasm_bindgen::JsValue::NULL,
                        &wasm_bindgen::JsValue::from_str("WebSocket request failed"),
                    );
                });
            ws.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
            ws.set_onerror(Some(onerror.as_ref().unchecked_ref()));
            if let Err(err) = ws.send_with_str(&message) {
                let _ = reject.call1(&wasm_bindgen::JsValue::NULL, &err);
            }
            onmessage.forget();
            onerror.forget();
        });
        let raw = JsFuture::from(promise)
            .await
            .map_err(|err| format!("{method} request failed: {err:?}"))?
            .as_string()
            .ok_or_else(|| format!("{method} returned non-text response"))?;
        let response: Value = serde_json::from_str(&raw)
            .map_err(|err| format!("{method} returned invalid JSON: {err}"))?;
        if response["id"].as_i64() != Some(id) {
            return Err(format!(
                "{method} returned response for a different request"
            ));
        }
        if let Some(error) = response.get("error") {
            return Err(error["message"]
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| format!("{method} failed: {error}")));
        }
        Ok(response.get("result").cloned().unwrap_or(Value::Null))
    }

    fn notify(&self, method: &str, params: Value) -> Result<(), String> {
        self.ws
            .send_with_str(&serde_json::json!({ "method": method, "params": params }).to_string())
            .map_err(|err| format!("{method} notify failed: {err:?}"))
    }
}
