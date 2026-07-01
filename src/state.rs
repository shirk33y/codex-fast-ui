use crate::types::*;
use dioxus::prelude::*;

/// Load session data from JSON transcripts.
pub fn use_session_data() -> Resource<Result<Vec<Turn>, String>> {
    use_resource(|| async move { load_session_file().await })
}

async fn load_session_file() -> Result<Vec<Turn>, String> {
    let json_data = fetch_file().await?;
    if json_data.trim().is_empty() {
        return Err("Session file is empty.".to_string());
    }

    if let Ok(session) = serde_json::from_str::<SessionFile>(&json_data) {
        return Ok(group_turns(&session.records));
    }

    let records: Vec<SessionRecord> = json_data
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() { None }
            else { serde_json::from_str(trimmed).ok() }
        })
        .collect();

    if !records.is_empty() {
        return Ok(group_turns(&records));
    }

    Err("Could not parse session file. Expected JSON or JSONL.".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
async fn fetch_file() -> Result<String, String> {
    let names = [
        "codex-dioxus-ui-session.json",
        "../codex-dioxus-ui-session.json",
        ".agents/codex-dioxus-ui-session.json",
        "../.agents/codex-dioxus-ui-session.json",
    ];
    for name in &names {
        if let Ok(data) = std::fs::read_to_string(name) {
            if !data.trim().is_empty() {
                return Ok(data);
            }
        }
    }
    Err("No session file found. Copy a codex session .json to the project root.".to_string())
}

#[cfg(target_arch = "wasm32")]
async fn fetch_file() -> Result<String, String> {
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_futures::JsFuture;

    let window = web_sys::window().ok_or("No window")?;
    let init = web_sys::RequestInit::new();
    init.set_method("GET");
    let request = web_sys::Request::new_with_str_and_init(
        "/codex-dioxus-ui-session.json",
        &init,
    ).map_err(|e| format!("Request creation failed: {:?}", e))?;

    let resp_promise = window.fetch_with_request(&request);
    let resp_value = JsFuture::from(resp_promise)
        .await
        .map_err(|e| format!("Fetch failed: {:?}", e))?;
    let resp: web_sys::Response = resp_value
        .dyn_into()
        .map_err(|_| "Response is not a Response object".to_string())?;

    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }

    let text_promise = resp.text().map_err(|e| format!("text() failed: {:?}", e))?;
    let text_value = JsFuture::from(text_promise)
        .await
        .map_err(|e| format!("text() future failed: {:?}", e))?;
    let text = text_value
        .as_string()
        .ok_or("Response text is not a string")?;
    Ok(text)
}

fn group_turns(records: &[SessionRecord]) -> Vec<Turn> {
    let mut turns: Vec<Turn> = Vec::new();
    let mut current_items: Vec<ThreadItem> = Vec::new();
    let mut current_turn_id: Option<String> = None;
    let mut last_user_text: Option<String> = None;

    for record in records {
        match record.record_type.as_str() {
            "turn_context" => {
                if !current_items.is_empty() || last_user_text.is_some() {
                    turns.push(Turn {
                        user_message: last_user_text.take(),
                        items: std::mem::take(&mut current_items),
                        turn_id: current_turn_id.take(),
                    });
                }
                current_turn_id = record.payload["turn_id"].as_str().map(String::from);
            }
            "event_msg" => {
                let event_type = record.payload["type"].as_str().unwrap_or("");
                match event_type {
                    "user_message" => {
                        if !current_items.is_empty() || last_user_text.is_some() {
                            turns.push(Turn {
                                user_message: last_user_text.take(),
                                items: std::mem::take(&mut current_items),
                                turn_id: current_turn_id.take(),
                            });
                        }
                        last_user_text = record.payload["message"]
                            .as_str()
                            .or_else(|| record.payload["text"].as_str())
                            .map(String::from);
                    }
                    "token_count" => {}
                    _ => {
                        if let Some(item) = map_event_to_item(event_type, &record.payload) {
                            current_items.push(item);
                        }
                    }
                }
            }
            "response_item" => {
                if let Some(item) = map_payload_to_item(&record.payload) {
                    current_items.push(item);
                }
            }
            "session_meta" | "compacted" => {}
            _ => {
                if let Some(item) = map_payload_to_item(&record.payload) {
                    current_items.push(item);
                }
            }
        }
    }

    if !current_items.is_empty() || last_user_text.is_some() {
        turns.push(Turn {
            user_message: last_user_text.take(),
            items: std::mem::take(&mut current_items),
            turn_id: current_turn_id.take(),
        });
    }

    turns
}

/// Map a response_item payload to a ThreadItem.
/// Returns None for messages that should be hidden (developer/system role, empty).
fn map_payload_to_item(payload: &serde_json::Value) -> Option<ThreadItem> {
    let item_type = payload["type"].as_str()?;

    // Delegate to type-specific mapper
    let item = match item_type {
        "message" => {
            let role = payload["role"].as_str().unwrap_or("assistant");
            // Hide developer/system messages — they are system instructions, not conversation
            if role == "developer" || role == "system" {
                return None;
            }
            let text = extract_text(payload);
            if role == "user" {
                ThreadItem::UserMessage {
                    id: payload["id"].as_str().unwrap_or("").to_string(),
                    text,
                }
            } else {
                ThreadItem::AgentMessage {
                    id: payload["id"].as_str().unwrap_or("").to_string(),
                    text,
                    phase: None,
                }
            }
        }
        "reasoning" => ThreadItem::Reasoning {
            id: payload["id"].as_str().unwrap_or("").to_string(),
            summary: payload["summary"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                .unwrap_or_default(),
            content: payload["content"]
                .as_array()
                .map(|a| {
                    a.iter().filter_map(|v| {
                        v.as_str().map(String::from)
                            .or_else(|| v["text"].as_str().map(String::from))
                    }).collect()
                })
                .unwrap_or_default(),
        },
        "function_call" => ThreadItem::CommandExecution {
            id: payload["id"].as_str().or_else(|| payload["call_id"].as_str()).unwrap_or("").to_string(),
            command: payload["arguments"]["cmd"].as_str().unwrap_or("").to_string(),
            cwd: payload["arguments"]["cwd"].as_str().map(String::from),
            status: "running".to_string(),
            output: None,
            exit_code: None,
            duration_ms: None,
        },
        "function_call_output" => ThreadItem::CommandExecution {
            id: payload["id"].as_str().or_else(|| payload["call_id"].as_str()).unwrap_or("").to_string(),
            command: String::new(),
            cwd: None,
            status: "completed".to_string(),
            output: payload["output"].as_str().map(String::from),
            exit_code: None,
            duration_ms: None,
        },
        "custom_tool_call" => ThreadItem::DynamicToolCall {
            id: payload["id"].as_str().or_else(|| payload["call_id"].as_str()).unwrap_or("").to_string(),
            namespace: payload["namespace"].as_str().map(String::from),
            tool: payload["name"].as_str().unwrap_or("").to_string(),
            status: "running".to_string(),
            success: None,
            duration_ms: None,
        },
        "custom_tool_call_output" => ThreadItem::DynamicToolCall {
            id: payload["id"].as_str().or_else(|| payload["call_id"].as_str()).unwrap_or("").to_string(),
            namespace: None,
            tool: String::new(),
            status: "completed".to_string(),
            success: payload["success"].as_bool(),
            duration_ms: None,
        },
        "tool_search_call" => ThreadItem::WebSearch {
            id: payload["id"].as_str().unwrap_or("").to_string(),
            query: payload["arguments"]["query"].as_str().unwrap_or("").to_string(),
        },
        "tool_search_output" => ThreadItem::WebSearch {
            id: payload["id"].as_str().unwrap_or("").to_string(),
            query: String::new(),
        },
        _ => {
            if let Some(content) = payload.get("content") {
                let text = extract_text_from_content(content);
                let role = payload["role"].as_str().unwrap_or("assistant");
                match role {
                    "user" => ThreadItem::UserMessage {
                        id: payload["id"].as_str().unwrap_or("").to_string(),
                        text,
                    },
                    _ => ThreadItem::AgentMessage {
                        id: payload["id"].as_str().unwrap_or("").to_string(),
                        text,
                        phase: None,
                    },
                }
            } else {
                ThreadItem::Raw {
                    id: payload["id"].as_str().map(String::from),
                    label: item_type.to_string(),
                    data: payload.clone(),
                }
            }
        }
    };

    Some(item)
}

fn map_event_to_item(event_type: &str, payload: &serde_json::Value) -> Option<ThreadItem> {
    Some(match event_type {
        "task_started" => ThreadItem::Raw {
            id: payload["turn_id"].as_str().map(String::from),
            label: "task_started".to_string(),
            data: payload.clone(),
        },
        "task_complete" => ThreadItem::Raw {
            id: payload["turn_id"].as_str().map(String::from),
            label: "task_complete".to_string(),
            data: payload.clone(),
        },
        "turn_aborted" => ThreadItem::Raw {
            id: payload["turn_id"].as_str().map(String::from),
            label: "turn_aborted".to_string(),
            data: payload.clone(),
        },
        "patch_apply_end" => ThreadItem::FileChange {
            id: payload["turn_id"].as_str().unwrap_or("").to_string(),
            status: "applied".to_string(),
        },
        "context_compacted" => ThreadItem::ContextCompaction {
            id: payload["turn_id"].as_str().unwrap_or("").to_string(),
        },
        "mcp_tool_call_end" => ThreadItem::McpToolCall {
            id: payload["turn_id"].as_str().unwrap_or("").to_string(),
            server: payload["server"].as_str().unwrap_or("").to_string(),
            tool: payload["tool"].as_str().unwrap_or("").to_string(),
            status: "completed".to_string(),
            result: None,
            error: None,
            duration_ms: None,
        },
        _ => return None,
    })
}

fn extract_text(payload: &serde_json::Value) -> String {
    if let Some(text) = payload["text"].as_str() {
        return text.to_string();
    }
    if let Some(content) = payload["content"].as_array() {
        return extract_text_from_content_array(content);
    }
    if let Some(content) = payload.get("content") {
        return extract_text_from_content(content);
    }
    String::new()
}

fn extract_text_from_content(content: &serde_json::Value) -> String {
    match content {
        serde_json::Value::Array(arr) => extract_text_from_content_array(arr),
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Object(obj) => obj
            .get("text")
            .and_then(|v| v.as_str())
            .or_else(|| obj.get("value").and_then(|v| v.as_str()))
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    }
}

fn extract_text_from_content_array(content: &[serde_json::Value]) -> String {
    let mut parts = Vec::new();
    for item in content {
        if let serde_json::Value::Object(obj) = item {
            if let Some(text) = obj.get("text").and_then(|v| v.as_str()) {
                parts.push(text.to_string());
            }
        }
    }
    parts.join("\n")
}
