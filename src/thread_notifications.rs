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
    let has_thread_id = frame
        .params
        .get("threadId")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|thread_id| !thread_id.trim().is_empty());
    match frame.method.as_str() {
        "thread/status/changed" => has_thread_id && frame.params.get("status").is_some(),
        "thread/name/updated" | "thread/archived" | "thread/deleted" => has_thread_id,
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
        _ => false,
    }
}
