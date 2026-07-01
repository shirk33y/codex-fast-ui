use crate::types::*;
use dioxus::prelude::*;
use std::collections::HashMap;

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
            let t = line.trim();
            if t.is_empty() { None } else { serde_json::from_str(t).ok() }
        })
        .collect();
    if !records.is_empty() {
        return Ok(group_turns(&records));
    }
    Err("Could not parse session file. Expected JSON or JSONL.".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
async fn fetch_file() -> Result<String, String> {
    for name in &["codex-dioxus-ui-session.json"] {
        if let Ok(d) = std::fs::read_to_string(name) {
            if !d.trim().is_empty() { return Ok(d); }
        }
    }
    Err("No session file found".to_string())
}

#[cfg(target_arch = "wasm32")]
async fn fetch_file() -> Result<String, String> {
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_futures::JsFuture;
    let window = web_sys::window().ok_or("No window")?;
    let init = web_sys::RequestInit::new();
    let request = web_sys::Request::new_with_str_and_init("/codex-dioxus-ui-session.json", &init)
        .map_err(|e| format!("Request failed: {:?}", e))?;
    let resp: web_sys::Response = JsFuture::from(window.fetch_with_request(&request))
        .await.map_err(|e| format!("Fetch failed: {:?}", e))?
        .dyn_into().map_err(|_| "Not a Response".to_string())?;
    if !resp.ok() { return Err(format!("HTTP {}", resp.status())); }
    let text: String = JsFuture::from(resp.text().map_err(|e| format!("text() failed: {:?}", e))?)
        .await.map_err(|e| format!("text future: {:?}", e))?
        .as_string().ok_or("Not a string")?;
    Ok(text)
}

fn group_turns(records: &[SessionRecord]) -> Vec<Turn> {
    let mut turns: Vec<Turn> = Vec::new();
    let mut current_items: Vec<ThreadItem> = Vec::new();
    let mut current_turn_id: Option<String> = None;
    let mut last_user_text: Option<String> = None;
    // Pending function_call outputs keyed by call_id — merged with preceding call
    let mut pending_outputs: HashMap<String, serde_json::Value> = HashMap::new();

    for record in records {
        match record.record_type.as_str() {
            "turn_context" => {
                flush_turn(&mut turns, &mut current_items, &mut last_user_text, &mut current_turn_id);
                current_turn_id = record.payload["turn_id"].as_str().map(String::from);
            }
            "event_msg" => {
                let event_type = record.payload["type"].as_str().unwrap_or("");
                match event_type {
                    "user_message" => {
                        flush_turn(&mut turns, &mut current_items, &mut last_user_text, &mut current_turn_id);
                        let raw_text = record.payload["message"].as_str()
                            .or_else(|| record.payload["text"].as_str())
                            .map(String::from);
                        last_user_text = raw_text.and_then(|t| {
                            if is_injected_user_msg(&t) { None } else { Some(t) }
                        });
                    }
                    "token_count" => {}
                    "task_started" | "task_complete" | "turn_aborted" => {}
                    _ => {
                        if let Some(item) = map_event_to_item(event_type, &record.payload) {
                            current_items.push(item);
                        }
                    }
                }
            }
            "response_item" => {
                let item_type = record.payload["type"].as_str().unwrap_or("");
                match item_type {
                    "function_call_output" => {
                        // Store output by call_id for merging with the call
                        let call_id = record.payload["call_id"].as_str().unwrap_or("").to_string();
                        pending_outputs.insert(call_id, record.payload.clone());
                    }
                    _ => {
                        if let Some(mut item) = map_payload_to_item(&record.payload) {
                            // Check if this is a function_call with a pending output
                            if let ThreadItem::CommandExecution { ref id, .. } = item {
                                if let Some(output_payload) = pending_outputs.remove(id) {
                                    // Merge output into this item
                                    if let ThreadItem::CommandExecution {
                                        ref mut output,
                                        ref mut status,
                                        ref mut exit_code,
                                        duration_ms: _,
                                        ..
                                    } = item
                                    {
                                        *status = "completed".to_string();
                                        *output = output_payload["output"].as_str().map(String::from);
                                        // Try to map exit_code from output
                                        if let Some(code) = output_payload["output"].as_str()
                                            .and_then(|s| s.trim().rsplit("exit code: ").nth(1))
                                            .and_then(|s| s.split('\n').next())
                                            .and_then(|s| s.trim().split(' ').next())
                                            .and_then(|s| s.parse::<i32>().ok())
                                        {
                                            *exit_code = Some(code);
                                        }
                                    }
                                }
                            }
                            current_items.push(item);
                        }
                    }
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

    flush_turn(&mut turns, &mut current_items, &mut last_user_text, &mut current_turn_id);
    turns
}

fn flush_turn(turns: &mut Vec<Turn>, items: &mut Vec<ThreadItem>, user_text: &mut Option<String>, turn_id: &mut Option<String>) {
    if !items.is_empty() || user_text.is_some() {
        turns.push(Turn {
            user_message: user_text.take(),
            items: std::mem::take(items),
            turn_id: turn_id.take(),
        });
    }
}

fn is_injected_user_msg(text: &str) -> bool {
    let t = text.trim();
    t.starts_with("<turn_aborted>")
        || t.starts_with("<environment_context>")
        || t.contains("<INSTRUCTIONS>")
        || t.contains("# AGENTS.md instructions")
        || t.starts_with("# In app browser:")
        || t.starts_with("# Files mentioned by the user:")
        || t.starts_with("## codex-clipboard-")
}

fn map_payload_to_item(payload: &serde_json::Value) -> Option<ThreadItem> {
    let item_type = payload["type"].as_str()?;

    let item = match item_type {
        "message" => {
            let role = payload["role"].as_str().unwrap_or("assistant");
            // Skip developer/system/system instructions
            if role == "developer" || role == "system" { return None; }
            // Skip user messages — they are handled via event_msg.user_message
            if role == "user" { return None; }
            let text = extract_text(payload);
            if text.trim().is_empty() { return None; }
            ThreadItem::AgentMessage {
                id: payload["id"].as_str().unwrap_or("").to_string(),
                text,
                phase: None,
            }
        }
        "reasoning" => ThreadItem::Reasoning {
            id: payload["id"].as_str().unwrap_or("").to_string(),
            summary: payload["summary"].as_array().map(|a| {
                a.iter().filter_map(|v| v.as_str().map(String::from)).collect()
            }).unwrap_or_default(),
            content: payload["content"].as_array().map(|a| {
                a.iter().filter_map(|v| {
                    v.as_str().map(String::from).or_else(|| v["text"].as_str().map(String::from))
                }).collect()
            }).unwrap_or_default(),
        },
        "function_call" => ThreadItem::CommandExecution {
            id: payload["id"].as_str().or_else(|| payload["call_id"].as_str()).unwrap_or("").to_string(),
            command: payload["arguments"]["cmd"].as_str().unwrap_or("").to_string(),
            cwd: payload["arguments"]["cwd"].as_str().map(String::from),
            status: "running".to_string(), output: None, exit_code: None, duration_ms: None,
        },
        "custom_tool_call" => ThreadItem::DynamicToolCall {
            id: payload["id"].as_str().or_else(|| payload["call_id"].as_str()).unwrap_or("").to_string(),
            namespace: payload["namespace"].as_str().map(String::from),
            tool: payload["name"].as_str().unwrap_or("").to_string(),
            status: "running".to_string(), success: None, duration_ms: None,
        },
        "custom_tool_call_output" => ThreadItem::DynamicToolCall {
            id: payload["id"].as_str().or_else(|| payload["call_id"].as_str()).unwrap_or("").to_string(),
            namespace: None, tool: String::new(), status: "completed".to_string(),
            success: payload["success"].as_bool(), duration_ms: None,
        },
        "tool_search_call" => ThreadItem::WebSearch {
            id: payload["id"].as_str().unwrap_or("").to_string(),
            query: payload["arguments"]["query"].as_str().unwrap_or("").to_string(),
        },
        "tool_search_output" => ThreadItem::WebSearch {
            id: payload["id"].as_str().unwrap_or("").to_string(), query: String::new(),
        },
        _ => {
            if let Some(content) = payload.get("content") {
                let text = extract_text_from_content(content);
                if text.contains("<INSTRUCTIONS>") || text.contains("# AGENTS.md instructions") {
                    return None;
                }
                let role = payload["role"].as_str().unwrap_or("assistant");
                if role == "user" { return None; }
                ThreadItem::AgentMessage {
                    id: payload["id"].as_str().unwrap_or("").to_string(), text, phase: None,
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
    match event_type {
        "task_started" | "task_complete" | "turn_aborted" => None,
        "patch_apply_end" => Some(ThreadItem::FileChange {
            id: payload["turn_id"].as_str().unwrap_or("").to_string(),
            status: "applied".to_string(),
        }),
        "context_compacted" => Some(ThreadItem::ContextCompaction {
            id: payload["turn_id"].as_str().unwrap_or("").to_string(),
        }),
        "mcp_tool_call_end" => Some(ThreadItem::McpToolCall {
            id: payload["turn_id"].as_str().unwrap_or("").to_string(),
            server: payload["server"].as_str().unwrap_or("").to_string(),
            tool: payload["tool"].as_str().unwrap_or("").to_string(),
            status: "completed".to_string(), result: None, error: None, duration_ms: None,
        }),
        _ => None,
    }
}

fn extract_text(payload: &serde_json::Value) -> String {
    if let Some(text) = payload["text"].as_str() { return text.to_string(); }
    if let Some(content) = payload["content"].as_array() { return extract_text_from_content_array(content); }
    if let Some(content) = payload.get("content") { return extract_text_from_content(content); }
    String::new()
}

fn extract_text_from_content(content: &serde_json::Value) -> String {
    match content {
        serde_json::Value::Array(arr) => extract_text_from_content_array(arr),
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Object(obj) => obj.get("text")
            .and_then(|v| v.as_str())
            .or_else(|| obj.get("value").and_then(|v| v.as_str()))
            .unwrap_or("").to_string(),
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
