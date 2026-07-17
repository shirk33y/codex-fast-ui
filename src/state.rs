use crate::types::*;
use std::collections::HashMap;

#[cfg(test)]
#[path = "state_test.rs"]
mod state_test;

pub async fn load_session_file() -> Result<Vec<Turn>, String> {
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
            if t.is_empty() {
                None
            } else {
                serde_json::from_str(t).ok()
            }
        })
        .collect();
    if !records.is_empty() {
        return Ok(group_turns(&records));
    }
    Err("Could not parse session file. Expected JSON or JSONL.".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
async fn fetch_file() -> Result<String, String> {
    for name in &[
        "public/codex-dioxus-ui-session.jsonl",
        "public/codex-dioxus-ui-session.json",
        "codex-dioxus-ui-session.jsonl",
        "codex-dioxus-ui-session.json",
    ] {
        if let Ok(d) = std::fs::read_to_string(name) {
            if !d.trim().is_empty() {
                return Ok(d);
            }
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
    let request = web_sys::Request::new_with_str_and_init("/codex-dioxus-ui-session.jsonl", &init)
        .map_err(|e| format!("Request failed: {:?}", e))?;
    let resp: web_sys::Response = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|e| format!("Fetch failed: {:?}", e))?
        .dyn_into()
        .map_err(|_| "Not a Response".to_string())?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let text: String = JsFuture::from(resp.text().map_err(|e| format!("text() failed: {:?}", e))?)
        .await
        .map_err(|e| format!("text future: {:?}", e))?
        .as_string()
        .ok_or("Not a string")?;
    Ok(text)
}

pub(crate) fn group_turns(records: &[SessionRecord]) -> Vec<Turn> {
    let mut turns: Vec<Turn> = Vec::new();
    let mut current_items: Vec<ThreadItem> = Vec::new();
    let mut current_turn_id: Option<String> = None;
    let mut current_turn_status: Option<String> = None;
    let mut current_work_duration_ms: Option<i64> = None;
    let mut last_user_text: Option<String> = None;

    // First pass: collect all function_call_outputs keyed by call_id.
    // Outputs appear AFTER the call in the log, so we index them ahead.
    let output_map: HashMap<&str, &serde_json::Value> = records
        .iter()
        .filter(|r| {
            r.record_type == "response_item"
                && r.payload.get("type").and_then(|v| v.as_str()) == Some("function_call_output")
        })
        .filter_map(|r| r.payload["call_id"].as_str().map(|id| (id, &r.payload)))
        .collect();

    for record in records {
        match record.record_type.as_str() {
            "turn_context" => {
                flush_turn(
                    &mut turns,
                    &mut current_items,
                    &mut last_user_text,
                    &mut current_turn_id,
                    &mut current_turn_status,
                    &mut current_work_duration_ms,
                );
                current_turn_id = record.payload["turn_id"].as_str().map(String::from);
            }
            "event_msg" => {
                let event_type = record.payload["type"].as_str().unwrap_or("");
                match event_type {
                    "user_message" => {
                        flush_turn(
                            &mut turns,
                            &mut current_items,
                            &mut last_user_text,
                            &mut current_turn_id,
                            &mut current_turn_status,
                            &mut current_work_duration_ms,
                        );
                        let raw_text = record.payload["message"]
                            .as_str()
                            .or_else(|| record.payload["text"].as_str())
                            .map(String::from);
                        last_user_text = raw_text.and_then(|t| {
                            if is_injected_user_msg(&t) {
                                None
                            } else {
                                Some(t)
                            }
                        });
                    }
                    "token_count" | "task_started" => {}
                    "turn_aborted" => apply_turn_aborted(
                        &mut turns,
                        &current_turn_id,
                        &mut current_turn_status,
                        &mut current_work_duration_ms,
                        &record.payload,
                    ),
                    "task_complete" => {
                        current_work_duration_ms = record.payload["duration_ms"].as_i64();
                    }
                    _ => {
                        if let Some(item) = map_event_to_item(event_type, &record.payload) {
                            current_items.push(item);
                        }
                    }
                }
            }
            "response_item" => {
                let item_type = record.payload["type"].as_str().unwrap_or("");
                // Skip function_call_output — merged into the call via output_map
                if item_type == "function_call_output" {
                    continue;
                }
                if let Some(mut item) = map_payload_to_item(&record.payload) {
                    // If this is a function_call with a matching output, merge it
                    if let ThreadItem::CommandExecution {
                        ref id,
                        ref mut output,
                        ref mut status,
                        ref mut exit_code,
                        duration_ms: _,
                        ..
                    } = item
                    {
                        if let Some(out_payload) = output_map.get(id.as_str()) {
                            *status = "completed".to_string();
                            *output = out_payload["output"].as_str().map(String::from);
                            if let Some(code) = out_payload["output"]
                                .as_str()
                                .and_then(|s| s.trim().rsplit("exit code: ").nth(1))
                                .and_then(|s| s.split('\n').next())
                                .and_then(|s| s.trim().split(' ').next())
                                .and_then(|s| s.parse::<i32>().ok())
                            {
                                *exit_code = Some(code);
                            }
                        }
                    }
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

    flush_turn(
        &mut turns,
        &mut current_items,
        &mut last_user_text,
        &mut current_turn_id,
        &mut current_turn_status,
        &mut current_work_duration_ms,
    );
    turns
}

fn flush_turn(
    turns: &mut Vec<Turn>,
    items: &mut Vec<ThreadItem>,
    user_text: &mut Option<String>,
    turn_id: &mut Option<String>,
    status: &mut Option<String>,
    work_duration_ms: &mut Option<i64>,
) {
    if !items.is_empty() || user_text.is_some() {
        turns.push(Turn {
            user_message: user_text.take(),
            user_inputs: Vec::new(),
            items: std::mem::take(items),
            turn_id: turn_id.take(),
            status: status.take(),
            work_duration_ms: work_duration_ms.take(),
            active_started_at_ms: None,
        });
    }
}

fn apply_turn_aborted(
    turns: &mut [Turn],
    current_turn_id: &Option<String>,
    current_status: &mut Option<String>,
    current_work_duration_ms: &mut Option<i64>,
    payload: &serde_json::Value,
) {
    let turn_id = payload["turn_id"].as_str();
    let duration_ms = payload["duration_ms"].as_i64();
    if let Some(turn_id) = turn_id {
        if current_turn_id.as_deref() == Some(turn_id) {
            *current_status = Some("interrupted".to_string());
            if let Some(duration_ms) = duration_ms {
                *current_work_duration_ms = Some(duration_ms);
            }
            return;
        }
        if let Some(turn) = turns
            .iter_mut()
            .find(|turn| turn.turn_id.as_deref() == Some(turn_id))
        {
            turn.status = Some("interrupted".to_string());
            if let Some(duration_ms) = duration_ms {
                turn.work_duration_ms = Some(duration_ms);
            }
            return;
        }
    }
    if current_turn_id.is_some() {
        *current_status = Some("interrupted".to_string());
        if let Some(duration_ms) = duration_ms {
            *current_work_duration_ms = Some(duration_ms);
        }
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
            if role == "developer" || role == "system" || role == "commentary" {
                return None;
            }
            // Skip user messages — they are handled via event_msg.user_message
            if role == "user" {
                return None;
            }
            let text = extract_text(payload);
            if text.trim().is_empty() {
                return None;
            }
            ThreadItem::AgentMessage {
                id: payload["id"].as_str().unwrap_or("").to_string(),
                text,
                phase: None,
            }
        }
        "reasoning" => ThreadItem::Reasoning {
            id: payload["id"].as_str().unwrap_or("").to_string(),
            summary: payload["summary"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default(),
            content: payload["content"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| {
                            v.as_str()
                                .map(String::from)
                                .or_else(|| v["text"].as_str().map(String::from))
                        })
                        .collect()
                })
                .unwrap_or_default(),
        },
        "function_call" => {
            let args_str = payload["arguments"].as_str().unwrap_or("{}");
            let args: serde_json::Value = serde_json::from_str(args_str)
                .unwrap_or(serde_json::Value::Object(Default::default()));
            let name = payload["name"].as_str().unwrap_or("");
            let id = payload["id"]
                .as_str()
                .or_else(|| payload["call_id"].as_str())
                .unwrap_or("")
                .to_string();
            match name {
                "exec_command" => ThreadItem::CommandExecution {
                    id,
                    command: args["cmd"].as_str().unwrap_or("").to_string(),
                    cwd: args["cwd"].as_str().map(String::from),
                    status: "running".to_string(),
                    output: None,
                    exit_code: None,
                    duration_ms: None,
                },
                "update_plan" => ThreadItem::Plan {
                    id,
                    text: format_plan(&args),
                },
                "tool_search" => ThreadItem::WebSearch {
                    id,
                    query: args["query"].as_str().unwrap_or("").to_string(),
                    status: "running".to_string(),
                    action: None,
                },
                _ => ThreadItem::DynamicToolCall {
                    id,
                    namespace: None,
                    tool: human_function_name(name, &args),
                    arguments: args,
                    status: "completed".to_string(),
                    content_items: None,
                    success: None,
                    duration_ms: None,
                },
            }
        }
        "custom_tool_call" if payload["name"].as_str() == Some("apply_patch") => return None,
        "custom_tool_call" => ThreadItem::DynamicToolCall {
            id: payload["id"]
                .as_str()
                .or_else(|| payload["call_id"].as_str())
                .unwrap_or("")
                .to_string(),
            namespace: payload["namespace"].as_str().map(String::from),
            tool: human_function_name(payload["name"].as_str().unwrap_or(""), payload),
            arguments: payload
                .get("input")
                .filter(|value| !value.is_null())
                .or_else(|| payload.get("arguments"))
                .cloned()
                .unwrap_or(serde_json::Value::Null),
            status: "running".to_string(),
            content_items: None,
            success: None,
            duration_ms: None,
        },
        "custom_tool_call_output" => return None,
        "tool_search_call" => ThreadItem::WebSearch {
            id: payload["id"].as_str().unwrap_or("").to_string(),
            query: payload["arguments"]["query"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            status: "running".to_string(),
            action: payload.get("arguments").cloned(),
        },
        "tool_search_output" => ThreadItem::WebSearch {
            id: payload["id"].as_str().unwrap_or("").to_string(),
            query: String::new(),
            status: "completed".to_string(),
            action: None,
        },
        _ => {
            if let Some(content) = payload.get("content") {
                let text = extract_text_from_content(content);
                if text.contains("<INSTRUCTIONS>") || text.contains("# AGENTS.md instructions") {
                    return None;
                }
                let role = payload["role"].as_str().unwrap_or("assistant");
                if role == "user" {
                    return None;
                }
                ThreadItem::AgentMessage {
                    id: payload["id"].as_str().unwrap_or("").to_string(),
                    text,
                    phase: None,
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
            status: file_change_label(payload),
            entries: file_change_entries(payload),
        }),
        "context_compacted" => Some(ThreadItem::ContextCompaction {
            id: payload["turn_id"].as_str().unwrap_or("").to_string(),
        }),
        "mcp_tool_call_end" => Some(ThreadItem::McpToolCall {
            id: payload["call_id"]
                .as_str()
                .or_else(|| payload["id"].as_str())
                .or_else(|| payload["turn_id"].as_str())
                .unwrap_or("")
                .to_string(),
            server: payload["invocation"]["server"]
                .as_str()
                .or_else(|| payload["server"].as_str())
                .unwrap_or("")
                .to_string(),
            tool: payload["invocation"]["tool"]
                .as_str()
                .or_else(|| payload["tool"].as_str())
                .unwrap_or("")
                .to_string(),
            status: mcp_tool_status(payload).to_string(),
            arguments: payload
                .get("invocation")
                .and_then(|invocation| invocation.get("arguments"))
                .or_else(|| payload.get("arguments"))
                .cloned()
                .unwrap_or(serde_json::Value::Null),
            app_context: mcp_app_context_from_event(payload),
            mcp_app_resource_uri: payload["mcp_app_resource_uri"].as_str().map(String::from),
            plugin_id: payload["plugin_id"].as_str().map(String::from),
            result: mcp_tool_result(payload),
            error: mcp_tool_error(payload),
            duration_ms: event_duration_ms(payload),
        }),
        "warning" | "error" => Some(ThreadItem::Raw {
            id: payload["turn_id"].as_str().map(String::from),
            label: event_type.to_string(),
            data: payload.clone(),
        }),
        _ => None,
    }
}

fn mcp_tool_status(payload: &serde_json::Value) -> &'static str {
    if mcp_tool_error(payload).is_some() {
        "failed"
    } else {
        "completed"
    }
}

fn mcp_tool_result(payload: &serde_json::Value) -> Option<serde_json::Value> {
    let result = payload.get("result")?;
    if let Some(ok) = result.get("Ok") {
        return Some(ok.clone());
    }
    if result.get("Err").is_some() {
        return None;
    }
    Some(result.clone())
}

fn mcp_tool_error(payload: &serde_json::Value) -> Option<serde_json::Value> {
    let result = payload.get("result")?;
    if let Some(error) = result.get("Err") {
        return Some(serde_json::json!({ "message": error }));
    }
    result
        .get("isError")
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
        .then(|| result.clone())
}

fn mcp_app_context_from_event(payload: &serde_json::Value) -> Option<McpToolCallAppContext> {
    let connector_id = payload["connector_id"].as_str()?;
    Some(McpToolCallAppContext {
        connector_id: connector_id.to_string(),
        link_id: payload["link_id"].as_str().map(String::from),
        resource_uri: payload["mcp_app_resource_uri"].as_str().map(String::from),
        app_name: payload["app_name"].as_str().map(String::from),
        template_id: payload["template_id"].as_str().map(String::from),
        action_name: payload["action_name"].as_str().map(String::from),
    })
}

fn event_duration_ms(payload: &serde_json::Value) -> Option<i64> {
    payload["duration_ms"]
        .as_i64()
        .or_else(|| payload["durationMs"].as_i64())
        .or_else(|| {
            let duration = payload.get("duration")?;
            let secs = duration["secs"].as_i64()?;
            let nanos = duration["nanos"].as_i64().unwrap_or_default();
            Some(secs.saturating_mul(1_000).saturating_add(nanos / 1_000_000))
        })
}

fn format_plan(args: &serde_json::Value) -> String {
    let mut lines = Vec::new();
    if let Some(explanation) = args["explanation"].as_str() {
        if !explanation.trim().is_empty() {
            lines.push(explanation.trim().to_string());
        }
    }
    if let Some(plan) = args["plan"].as_array() {
        for item in plan {
            let step = item["step"].as_str().unwrap_or("").trim();
            if step.is_empty() {
                continue;
            }
            let marker = match item["status"].as_str().unwrap_or("") {
                "completed" => "[x]",
                "in_progress" => "[~]",
                _ => "[ ]",
            };
            lines.push(format!("{marker} {step}"));
        }
    }
    lines.join("\n")
}

fn file_change_label(payload: &serde_json::Value) -> String {
    let Some(changes) = payload["changes"].as_object() else {
        return "Edited files".to_string();
    };
    let created = changes
        .values()
        .filter(|change| change["type"].as_str() == Some("add"))
        .count();
    let edited = changes.len().saturating_sub(created);
    match (created, edited) {
        (1, 0) => "Created 1 file".to_string(),
        (n, 0) => format!("Created {n} files"),
        (0, 1) => "Edited 1 file".to_string(),
        (0, n) => format!("Edited {n} files"),
        (c, e) => format!("Changed {} files", c + e),
    }
}

fn file_change_entries(payload: &serde_json::Value) -> Vec<FileChangeEntry> {
    let Some(changes) = payload["changes"].as_object() else {
        return Vec::new();
    };
    changes
        .iter()
        .map(|(path, change)| {
            let content = change["content"].as_str().unwrap_or("");
            let fallback_additions = content.lines().count();
            let (additions, deletions) = change["diff"]
                .as_str()
                .map(diff_line_counts)
                .unwrap_or((fallback_additions, 0));
            FileChangeEntry {
                path: path.clone(),
                change_type: change["type"].as_str().unwrap_or("edit").to_string(),
                additions,
                deletions,
                diff: change["diff"].as_str().map(String::from),
            }
        })
        .collect()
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

fn human_function_name(name: &str, args: &serde_json::Value) -> String {
    match name {
        "automation_update" => args["name"]
            .as_str()
            .map(|n| format!("Suggested automation: {n}"))
            .unwrap_or_else(|| "Suggested automation".to_string()),
        "get_goal" => "Checked current goal".to_string(),
        "load_workspace_dependencies" => "Loaded workspace dependencies".to_string(),
        "list_mcp_resources" => "Listed MCP resources".to_string(),
        "write_stdin" => "Sent terminal input".to_string(),
        "" => "Tool call".to_string(),
        other => other.replace('_', " "),
    }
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
        serde_json::Value::Object(obj) => {
            let content_type = obj.get("type").and_then(|v| v.as_str());
            if matches!(content_type, Some("input_text")) {
                return String::new();
            }
            obj.get("text")
                .and_then(|v| v.as_str())
                .or_else(|| obj.get("value").and_then(|v| v.as_str()))
                .unwrap_or("")
                .to_string()
        }
        _ => String::new(),
    }
}

fn extract_text_from_content_array(content: &[serde_json::Value]) -> String {
    let mut parts = Vec::new();
    for item in content {
        if let serde_json::Value::Object(obj) = item {
            if matches!(obj.get("type").and_then(|v| v.as_str()), Some("input_text")) {
                continue;
            }
            if let Some(text) = obj.get("text").and_then(|v| v.as_str()) {
                parts.push(text.to_string());
            }
        } else if let serde_json::Value::String(text) = item {
            parts.push(text.clone());
        }
    }
    parts.join("\n")
}
