use crate::app_server;
use crate::types::ConversationSummary;

pub(crate) fn conversations_for_sidebar(
    thread_list: Option<&app_server::AppServerListResponse>,
    cached_threads: &[ConversationSummary],
    search_query: &str,
) -> Vec<ConversationSummary> {
    if !cached_threads.is_empty()
        && thread_list.is_none_or(|list| list.conversations.as_slice() != cached_threads)
    {
        return filter_conversations_for_search(cached_threads, search_query);
    }
    thread_list
        .map(|list| list.conversations.clone())
        .unwrap_or_else(|| filter_conversations_for_search(cached_threads, search_query))
}

pub(crate) fn filter_conversations_for_search(
    conversations: &[ConversationSummary],
    search_query: &str,
) -> Vec<ConversationSummary> {
    let search_query = search_query.trim();
    if search_query.is_empty() {
        return conversations.to_vec();
    }
    conversations
        .iter()
        .filter(|thread| thread.title.contains(search_query))
        .cloned()
        .collect()
}

pub(crate) fn live_thread_list_frame_applies_locally(
    frame: &app_server::AppServerPushedFrame,
) -> bool {
    match frame.method.as_str() {
        "thread/started" => thread_id_from_started_thread(&frame.params).is_some(),
        "thread/status/changed" => {
            has_thread_id_from_params(&frame.params) && frame.params.get("status").is_some()
        }
        "thread/name/updated"
        | "thread/archived"
        | "thread/unarchived"
        | "thread/deleted"
        | "thread/closed" => has_thread_id_from_params(&frame.params),
        _ => false,
    }
}

pub(crate) fn apply_live_thread_list_frames(
    conversations: &mut Vec<ConversationSummary>,
    frames: &[app_server::AppServerPushedFrame],
) -> bool {
    let mut changed = false;
    for frame in frames {
        changed = apply_live_thread_list_frame(conversations, frame) || changed;
    }
    changed
}

pub(crate) fn conversation_title_from_name_or_preview(name: Option<&str>, preview: &str) -> String {
    name.map(str::trim)
        .filter(|name| !name.is_empty())
        .or_else(|| preview.lines().next().map(str::trim))
        .filter(|title| !title.is_empty())
        .unwrap_or("Untitled conversation")
        .to_string()
}

fn apply_live_thread_list_frame(
    conversations: &mut Vec<ConversationSummary>,
    frame: &app_server::AppServerPushedFrame,
) -> bool {
    if frame.method == "thread/started" {
        let Some(summary) = summary_from_started_thread(&frame.params) else {
            return false;
        };
        if let Some(existing) = conversations
            .iter_mut()
            .find(|conversation| conversation.id == summary.id)
        {
            if existing == &summary {
                return false;
            }
            *existing = summary;
        } else {
            conversations.insert(0, summary);
        }
        conversations.sort_by_key(|thread| std::cmp::Reverse(thread.updated_at));
        return true;
    }
    let Some(thread_id) = frame
        .params
        .get("threadId")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|thread_id| !thread_id.is_empty())
    else {
        return false;
    };
    match frame.method.as_str() {
        "thread/status/changed" => {
            let Some(summary) = conversations
                .iter_mut()
                .find(|conversation| conversation.id == thread_id)
            else {
                return false;
            };
            let status = app_server::thread_status_label(&frame.params["status"]);
            if summary.status == status {
                return false;
            }
            summary.status = status;
            true
        }
        "thread/name/updated" => {
            let Some(summary) = conversations
                .iter_mut()
                .find(|conversation| conversation.id == thread_id)
            else {
                return false;
            };
            let title = conversation_title_from_name_or_preview(
                frame
                    .params
                    .get("threadName")
                    .and_then(serde_json::Value::as_str),
                &summary.preview,
            );
            if summary.title == title {
                return false;
            }
            summary.title = title;
            true
        }
        "thread/archived" | "thread/deleted" => {
            let original_len = conversations.len();
            conversations.retain(|conversation| conversation.id != thread_id);
            conversations.len() != original_len
        }
        "thread/unarchived" => {
            let Some(summary) = conversations
                .iter_mut()
                .find(|conversation| conversation.id == thread_id)
            else {
                return false;
            };
            if summary.status != "archived" {
                return false;
            }
            summary.status = "idle".to_string();
            true
        }
        "thread/closed" => {
            let Some(summary) = conversations
                .iter_mut()
                .find(|conversation| conversation.id == thread_id)
            else {
                return false;
            };
            if summary.status == "closed" {
                return false;
            }
            summary.status = "closed".to_string();
            true
        }
        _ => false,
    }
}

fn has_thread_id_from_params(params: &serde_json::Value) -> bool {
    params
        .get("threadId")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|thread_id| !thread_id.trim().is_empty())
}

fn thread_id_from_started_thread(params: &serde_json::Value) -> Option<&str> {
    params
        .get("thread")
        .and_then(|thread| thread.get("id"))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|thread_id| !thread_id.is_empty())
}

fn summary_from_started_thread(params: &serde_json::Value) -> Option<ConversationSummary> {
    let thread = params.get("thread")?;
    let id = thread_id_from_started_thread(params)?;
    let preview = thread
        .get("preview")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    let title = conversation_title_from_name_or_preview(
        thread.get("name").and_then(serde_json::Value::as_str),
        &preview,
    );
    Some(ConversationSummary {
        id: id.to_string(),
        title,
        preview,
        cwd: thread
            .get("cwd")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string(),
        updated_at: normalized_epoch_seconds(
            thread
                .get("recencyAt")
                .and_then(serde_json::Value::as_i64)
                .or_else(|| thread.get("updatedAt").and_then(serde_json::Value::as_i64))
                .unwrap_or_default(),
        ),
        status: app_server::thread_status_label(&thread["status"]),
    })
}

fn normalized_epoch_seconds(timestamp: i64) -> i64 {
    if timestamp.abs() >= 10_000_000_000 {
        timestamp / 1000
    } else {
        timestamp
    }
}
