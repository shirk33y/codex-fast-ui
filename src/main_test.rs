use super::{
    active_turn_steer_race, append_local_lifecycle_notices, apply_live_stream_frame_to_snapshot,
    apply_live_stream_frames_to_snapshot, apply_live_thread_list_frames, apply_project_assignments,
    apply_steer_response_to_live_snapshot, choose_default_model, choose_selected_thread_id,
    composer_draft_key, conversations_for_sidebar, cwd_for_prompt_submit,
    decode_recent_models_payload, decode_thread_cache_payload, default_effort_if_empty,
    default_new_chat_cwd, encode_recent_models_payload, encode_thread_cache_payload,
    filter_conversations_for_search, live_refresh_should_continue, live_snapshot_for_selected,
    live_stream_frame_applies_locally, live_stream_refresh_plan,
    live_stream_response_needs_render_yield, live_thread_snapshot_from_response, optional_string,
    project_choices_from_conversations, protected_thread_is_listed, remember_recent_model,
    remove_conversation_from_list, rename_conversation_in_list, replay_thread_id,
    restart_thread_resource, route_from_path_and_search, sanitize_recent_models,
    sanitize_thread_cache, sanitize_thread_project_assignments, should_apply_initial_url_thread_id,
    should_auto_select_thread, steer_request_for_submission, stream_frames_end_turn,
    thread_id_for_submit, thread_id_from_search, thread_resource_matches, thread_url_for_selection,
    top_app_notice, ActiveTurnSteerRace, LiveThreadSnapshot, LocalLifecycleNotice, ReplayRoute,
    ThreadCacheStorageAction, ThreadResourcePayload, ThreadResourceRefresh, MAX_RECENT_MODELS,
    MAX_THREAD_CACHE_CWD_CHARS, MAX_THREAD_CACHE_ENTRIES, MAX_THREAD_CACHE_PREVIEW_CHARS,
    MAX_THREAD_CACHE_STATUS_CHARS, MAX_THREAD_CACHE_STORAGE_BYTES, MAX_THREAD_CACHE_TITLE_CHARS,
    NEW_CHAT_THREAD_ID,
};
use crate::app_server::{
    AppServerListResponse, AppServerPushedFrame, AppServerStreamResponse, AppServerThreadResponse,
    TurnSteerRequest, TurnSteerResponse,
};
use crate::components::shell::StopTurnAction;
use crate::types::{ConversationSummary, ModelSummary, ThreadItem, Turn, UserInput};
use serde_json::json;
use std::collections::BTreeMap;

fn summary(id: &str) -> ConversationSummary {
    ConversationSummary {
        id: id.to_string(),
        title: format!("thread {id}"),
        preview: String::new(),
        cwd: "/workspace".to_string(),
        updated_at: 1,
        status: String::new(),
    }
}

#[test]
fn prefers_initial_thread_id() {
    let cached = [summary("cached")];
    let thread_list = [summary("listed")];
    let selected =
        choose_selected_thread_id(Some("listed".to_string()), &cached, Some(&thread_list));
    assert_eq!(selected.as_deref(), Some("listed"));
}

#[test]
fn ignores_stale_initial_thread_when_server_list_is_loaded() {
    let cached = [summary("cached")];
    let thread_list = [summary("listed")];
    let selected =
        choose_selected_thread_id(Some("stale".to_string()), &cached, Some(&thread_list));
    assert_eq!(selected.as_deref(), Some("listed"));
}

#[test]
fn falls_back_to_cached_thread_then_server_list() {
    let cached = [summary("cached")];
    let thread_list = [summary("listed")];

    let cached_selected = choose_selected_thread_id(None, &cached, Some(&thread_list));
    assert_eq!(cached_selected.as_deref(), Some("listed"));

    let listed_selected = choose_selected_thread_id(None, &[], Some(&thread_list));
    assert_eq!(listed_selected.as_deref(), Some("listed"));

    let cached_selected = choose_selected_thread_id(None, &cached, None);
    assert_eq!(cached_selected.as_deref(), Some("cached"));
}

#[test]
fn returns_none_when_no_sources_are_available() {
    let selected = choose_selected_thread_id(None, &[], None);
    assert!(selected.is_none());
}

#[test]
fn new_chat_mode_prevents_auto_selecting_first_thread() {
    let threads = [summary("thread-1")];

    assert!(should_auto_select_thread(
        None,
        false,
        false,
        false,
        Some(&threads)
    ));
    assert!(!should_auto_select_thread(
        None,
        true,
        false,
        false,
        Some(&threads)
    ));
    assert!(!should_auto_select_thread(
        Some("thread-1"),
        false,
        false,
        false,
        Some(&threads)
    ));
    assert!(!should_auto_select_thread(
        Some("stale-thread"),
        false,
        false,
        false,
        Some(&threads)
    ));
    assert!(!should_auto_select_thread(
        Some("stale-thread"),
        false,
        false,
        false,
        None
    ));
}

#[test]
fn sidebar_search_prevents_auto_selecting_filtered_results() {
    let threads = [summary("thread-1")];

    assert!(!should_auto_select_thread(
        None,
        false,
        false,
        true,
        Some(&threads)
    ));
    assert!(!should_auto_select_thread(
        Some("stale-thread"),
        false,
        false,
        true,
        Some(&threads)
    ));
}

#[test]
fn protected_new_thread_is_not_replaced_by_stale_thread_list() {
    let stale_threads = [summary("thread-alpha")];

    assert!(!should_auto_select_thread(
        Some("thread-new"),
        false,
        true,
        false,
        Some(&stale_threads)
    ));
    assert!(!should_auto_select_thread(
        Some("thread-new"),
        false,
        false,
        false,
        Some(&stale_threads)
    ));
}

#[test]
fn cached_threads_filter_by_title_for_sidebar_search_fallback() {
    let threads = [
        ConversationSummary {
            title: "Fix sidebar search".to_string(),
            ..summary("alpha")
        },
        ConversationSummary {
            title: "Improve rendering parity".to_string(),
            ..summary("beta")
        },
    ];

    let filtered = filter_conversations_for_search(&threads, "sidebar");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id, "alpha");

    let unfiltered = filter_conversations_for_search(&threads, "  ");
    assert_eq!(unfiltered, threads);
}

#[test]
fn sidebar_conversations_prefer_live_cached_overlay() {
    let server_list = AppServerListResponse {
        conversations: vec![ConversationSummary {
            title: "Old title".to_string(),
            status: "idle".to_string(),
            ..summary("alpha")
        }],
        error: None,
    };
    let cached = vec![ConversationSummary {
        title: "Renamed thread".to_string(),
        status: "running".to_string(),
        ..summary("alpha")
    }];

    let conversations = conversations_for_sidebar(Some(&server_list), &cached, "");
    assert_eq!(conversations, cached);

    let filtered = conversations_for_sidebar(Some(&server_list), &cached, "Renamed");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].title, "Renamed thread");
}

#[test]
fn thread_cache_sanitizer_drops_blank_ids_and_trims_fields() {
    let sanitized = sanitize_thread_cache(&[
        ConversationSummary {
            id: "  alpha  ".to_string(),
            title: "  Alpha title  ".to_string(),
            preview: "  Alpha preview  ".to_string(),
            cwd: "  /workspace  ".to_string(),
            updated_at: 42,
            status: "  idle  ".to_string(),
        },
        ConversationSummary {
            id: "   ".to_string(),
            ..summary("blank")
        },
    ]);

    assert_eq!(
        sanitized,
        vec![ConversationSummary {
            id: "alpha".to_string(),
            title: "Alpha title".to_string(),
            preview: "Alpha preview".to_string(),
            cwd: "/workspace".to_string(),
            updated_at: 42,
            status: "idle".to_string(),
        }]
    );
}

#[test]
fn thread_cache_sanitizer_caps_entries_and_text_size() {
    let long_text = "x".repeat(MAX_THREAD_CACHE_CWD_CHARS + 50);
    let conversations = (0..(MAX_THREAD_CACHE_ENTRIES + 5))
        .map(|index| ConversationSummary {
            id: format!("thread-{index}"),
            title: long_text.clone(),
            preview: long_text.clone(),
            cwd: long_text.clone(),
            updated_at: index as i64,
            status: long_text.clone(),
        })
        .collect::<Vec<_>>();

    let sanitized = sanitize_thread_cache(&conversations);

    assert_eq!(sanitized.len(), MAX_THREAD_CACHE_ENTRIES);
    assert_eq!(
        sanitized[0].title.chars().count(),
        MAX_THREAD_CACHE_TITLE_CHARS
    );
    assert_eq!(
        sanitized[0].preview.chars().count(),
        MAX_THREAD_CACHE_PREVIEW_CHARS
    );
    assert_eq!(sanitized[0].cwd.chars().count(), MAX_THREAD_CACHE_CWD_CHARS);
    assert_eq!(
        sanitized[0].status.chars().count(),
        MAX_THREAD_CACHE_STATUS_CHARS
    );
    assert_eq!(
        sanitized[MAX_THREAD_CACHE_ENTRIES - 1].id,
        format!("thread-{}", MAX_THREAD_CACHE_ENTRIES - 1)
    );
}

#[test]
fn thread_cache_sanitizer_collapses_multiline_sidebar_text() {
    let sanitized = sanitize_thread_cache(&[ConversationSummary {
        id: " alpha\nbeta ".to_string(),
        title: " First line\n\nSecond\tline ".to_string(),
        preview: " Prompt\nwith\r\nmany lines ".to_string(),
        cwd: " /workspace\n/project ".to_string(),
        updated_at: 42,
        status: " running\nnow ".to_string(),
    }]);

    assert_eq!(sanitized[0].id, "alpha beta");
    assert_eq!(sanitized[0].title, "First line Second line");
    assert_eq!(sanitized[0].preview, "Prompt with many lines");
    assert_eq!(sanitized[0].cwd, "/workspace /project");
    assert_eq!(sanitized[0].status, "running now");
}

#[test]
fn thread_cache_sanitizer_deduplicates_thread_ids() {
    let mut newer_duplicate = summary("alpha");
    newer_duplicate.title = "newer duplicate".to_string();

    let sanitized = sanitize_thread_cache(&[
        summary("alpha"),
        newer_duplicate,
        summary("beta"),
        ConversationSummary {
            id: " alpha ".to_string(),
            title: "trim duplicate".to_string(),
            ..summary("trimmed")
        },
    ]);

    assert_eq!(
        sanitized
            .iter()
            .map(|thread| thread.id.as_str())
            .collect::<Vec<_>>(),
        ["alpha", "beta"]
    );
    assert_eq!(sanitized[0].title, "thread alpha");
}

#[test]
fn thread_cache_decode_removes_corrupted_payload() {
    let decoded = decode_thread_cache_payload("{not-json");

    assert!(decoded.conversations.is_empty());
    assert_eq!(decoded.action, ThreadCacheStorageAction::Remove);
}

#[test]
fn thread_cache_decode_rewrites_non_canonical_payload() {
    let raw = serde_json::to_string(&vec![
        ConversationSummary {
            id: " alpha ".to_string(),
            title: " Alpha ".to_string(),
            preview: String::new(),
            cwd: " /workspace ".to_string(),
            updated_at: 10,
            status: " idle ".to_string(),
        },
        ConversationSummary {
            id: "alpha".to_string(),
            title: "duplicate".to_string(),
            preview: String::new(),
            cwd: "/workspace".to_string(),
            updated_at: 11,
            status: String::new(),
        },
    ])
    .unwrap();

    let decoded = decode_thread_cache_payload(&raw);

    assert_eq!(decoded.conversations.len(), 1);
    assert_eq!(decoded.conversations[0].id, "alpha");
    assert!(matches!(
        decoded.action,
        ThreadCacheStorageAction::Rewrite(_)
    ));
}

#[test]
fn thread_cache_decode_keeps_canonical_payload() {
    let conversations = vec![summary("alpha")];
    let raw = serde_json::to_string(&conversations).unwrap();
    let decoded = decode_thread_cache_payload(&raw);

    assert_eq!(decoded.conversations, conversations);
    assert_eq!(decoded.action, ThreadCacheStorageAction::Keep);
}

#[test]
fn thread_cache_decode_rewrites_large_legacy_sidebar_payload() {
    let raw = serde_json::to_string(&vec![ConversationSummary {
        id: "alpha".to_string(),
        title: format!("{}\n{}", "t".repeat(600), "extra"),
        preview: format!("{}\n{}", "p".repeat(2_048), "extra"),
        cwd: "/workspace".to_string(),
        updated_at: 10,
        status: String::new(),
    }])
    .unwrap();

    let decoded = decode_thread_cache_payload(&raw);

    assert_eq!(decoded.conversations.len(), 1);
    assert_eq!(
        decoded.conversations[0].title.chars().count(),
        MAX_THREAD_CACHE_TITLE_CHARS
    );
    assert_eq!(
        decoded.conversations[0].preview.chars().count(),
        MAX_THREAD_CACHE_PREVIEW_CHARS
    );
    assert!(matches!(
        decoded.action,
        ThreadCacheStorageAction::Rewrite(_)
    ));
}

#[test]
fn thread_cache_decode_removes_oversized_storage_payload() {
    let raw = format!(
        "[{}]",
        (0..(MAX_THREAD_CACHE_STORAGE_BYTES + 1))
            .map(|_| " ")
            .collect::<String>()
    );

    let decoded = decode_thread_cache_payload(&raw);

    assert!(decoded.conversations.is_empty());
    assert_eq!(decoded.action, ThreadCacheStorageAction::Remove);
}

#[test]
fn thread_cache_encode_caps_storage_payload_size() {
    let long_text = "x".repeat(MAX_THREAD_CACHE_CWD_CHARS);
    let conversations = (0..MAX_THREAD_CACHE_ENTRIES)
        .map(|index| ConversationSummary {
            id: format!("thread-{index}"),
            title: long_text.clone(),
            preview: long_text.clone(),
            cwd: long_text.clone(),
            updated_at: index as i64,
            status: long_text.clone(),
        })
        .collect::<Vec<_>>();

    let (sanitized, payload) = encode_thread_cache_payload(&conversations);

    assert!(payload.len() <= MAX_THREAD_CACHE_STORAGE_BYTES);
    assert!(sanitized.len() < MAX_THREAD_CACHE_ENTRIES);
    assert!(!sanitized.is_empty());
}

#[test]
fn remember_recent_model_promotes_and_limits_models() {
    let recent = vec![
        "model-a".to_string(),
        "model-b".to_string(),
        "model-c".to_string(),
        "model-d".to_string(),
    ];

    assert_eq!(
        remember_recent_model(&recent, "model-c"),
        ["model-c", "model-a", "model-b", "model-d"]
    );
    assert_eq!(
        remember_recent_model(&recent, "model-e"),
        ["model-e", "model-a", "model-b", "model-c"]
    );
    assert_eq!(remember_recent_model(&recent, "").len(), MAX_RECENT_MODELS);
}

#[test]
fn recent_model_payload_round_trips_sanitized_models() {
    let models = vec![
        " model-a ".to_string(),
        "model-b\nbeta".to_string(),
        "model-a".to_string(),
        String::new(),
        "model-c".to_string(),
        "model-d".to_string(),
        "model-e".to_string(),
    ];

    assert_eq!(
        sanitize_recent_models(&models),
        ["model-a", "model-b beta", "model-c", "model-d"]
    );

    let payload = encode_recent_models_payload(&models);
    assert_eq!(
        decode_recent_models_payload(&payload),
        ["model-a", "model-b beta", "model-c", "model-d"]
    );
    assert!(decode_recent_models_payload("{not-json").is_empty());
}

#[test]
fn live_thread_notifications_reconcile_sidebar_cache() {
    let mut conversations = vec![
        ConversationSummary {
            preview: "Alpha preview\nsecond line".to_string(),
            status: "idle".to_string(),
            ..summary("alpha")
        },
        summary("beta"),
        summary("gamma"),
    ];
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "thread/status/changed".to_string(),
            params: json!({
                "threadId": "alpha",
                "status": {
                    "type": "active",
                    "activeFlags": ["waitingOnApproval"]
                }
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "thread/name/updated".to_string(),
            params: json!({
                "threadId": "alpha",
                "threadName": "Renamed alpha"
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "thread/archived".to_string(),
            params: json!({ "threadId": "beta" }),
        },
        AppServerPushedFrame {
            id: None,
            method: "thread/deleted".to_string(),
            params: json!({ "threadId": "gamma" }),
        },
    ];

    assert!(frames.iter().all(live_stream_frame_applies_locally));
    assert!(apply_live_thread_list_frames(&mut conversations, &frames));

    assert_eq!(conversations.len(), 1);
    assert_eq!(conversations[0].id, "alpha");
    assert_eq!(conversations[0].title, "Renamed alpha");
    assert_eq!(conversations[0].status, "waiting on approval");
}

#[test]
fn live_thread_name_update_falls_back_to_preview_title() {
    let mut conversations = vec![ConversationSummary {
        preview: "Preview fallback\nwith detail".to_string(),
        title: "Old title".to_string(),
        ..summary("alpha")
    }];
    let frame = AppServerPushedFrame {
        id: None,
        method: "thread/name/updated".to_string(),
        params: json!({ "threadId": "alpha" }),
    };

    assert!(live_stream_frame_applies_locally(&frame));
    assert!(apply_live_thread_list_frames(&mut conversations, &[frame]));

    assert_eq!(conversations[0].title, "Preview fallback");
}

#[test]
fn live_thread_started_unarchived_and_closed_notifications_update_sidebar_cache() {
    let mut conversations = vec![
        ConversationSummary {
            status: "archived".to_string(),
            ..summary("archived")
        },
        ConversationSummary {
            status: "idle".to_string(),
            ..summary("closing")
        },
    ];
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "thread/started".to_string(),
            params: json!({
                "thread": {
                    "id": "new-thread",
                    "name": "New thread",
                    "preview": "first line\nsecond line",
                    "cwd": "/new",
                    "updatedAt": 2_000_000_000_000_i64,
                    "status": "active"
                }
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "thread/unarchived".to_string(),
            params: json!({ "threadId": "archived" }),
        },
        AppServerPushedFrame {
            id: None,
            method: "thread/closed".to_string(),
            params: json!({ "threadId": "closing" }),
        },
    ];

    assert!(frames.iter().all(live_stream_frame_applies_locally));
    assert!(apply_live_thread_list_frames(&mut conversations, &frames));

    let new_thread = conversations
        .iter()
        .find(|conversation| conversation.id == "new-thread")
        .expect("started thread inserted");
    assert_eq!(new_thread.title, "New thread");
    assert_eq!(new_thread.preview, "first line\nsecond line");
    assert_eq!(new_thread.cwd, "/new");
    assert_eq!(new_thread.updated_at, 2_000_000_000);
    assert_eq!(new_thread.status, "active");
    assert_eq!(
        conversations
            .iter()
            .find(|conversation| conversation.id == "archived")
            .map(|conversation| conversation.status.as_str()),
        Some("idle")
    );
    assert_eq!(
        conversations
            .iter()
            .find(|conversation| conversation.id == "closing")
            .map(|conversation| conversation.status.as_str()),
        Some("closed")
    );
}

#[test]
fn protected_thread_is_released_once_list_catches_up() {
    let stale_threads = [summary("thread-alpha")];
    let updated_threads = [summary("thread-new"), summary("thread-alpha")];

    assert!(!protected_thread_is_listed(
        Some("thread-new"),
        &stale_threads
    ));
    assert!(protected_thread_is_listed(
        Some("thread-new"),
        &updated_threads
    ));
    assert!(!protected_thread_is_listed(None, &updated_threads));
}

#[test]
fn stale_thread_resource_result_does_not_match_new_selection() {
    let new_thread_payload: ThreadResourcePayload = (
        Some("thread-new".to_string()),
        Some("New".to_string()),
        Vec::new(),
        None,
        Some("running".to_string()),
        None,
    );
    let beta_payload: ThreadResourcePayload = (
        Some("thread-beta".to_string()),
        Some("Beta".to_string()),
        Vec::new(),
        None,
        Some("idle".to_string()),
        None,
    );

    assert!(!thread_resource_matches(
        &new_thread_payload,
        Some("thread-beta")
    ));
    assert!(thread_resource_matches(&beta_payload, Some("thread-beta")));
}

#[test]
fn rapid_switching_only_accepts_the_current_thread_payload() {
    let alpha_payload: ThreadResourcePayload = (
        Some("thread-alpha".to_string()),
        Some("Alpha".to_string()),
        Vec::new(),
        None,
        Some("idle".to_string()),
        None,
    );
    let beta_payload: ThreadResourcePayload = (
        Some("thread-beta".to_string()),
        Some("Beta".to_string()),
        Vec::new(),
        None,
        Some("idle".to_string()),
        None,
    );
    let gamma_payload: ThreadResourcePayload = (
        Some("thread-gamma".to_string()),
        Some("Gamma".to_string()),
        Vec::new(),
        None,
        Some("idle".to_string()),
        None,
    );

    assert!(!thread_resource_matches(
        &alpha_payload,
        Some("thread-gamma")
    ));
    assert!(!thread_resource_matches(
        &beta_payload,
        Some("thread-gamma")
    ));
    assert!(thread_resource_matches(
        &gamma_payload,
        Some("thread-gamma")
    ));
    assert!(live_refresh_should_continue(
        "thread-alpha",
        Some("thread-gamma")
    ));
}

#[test]
fn new_chat_submission_stays_selected_through_stale_and_fresh_lists() {
    let stale_threads = [summary("thread-alpha")];
    let fresh_threads = [summary("thread-new"), summary("thread-alpha")];
    let new_thread_payload: ThreadResourcePayload = (
        Some("thread-new".to_string()),
        Some("New title".to_string()),
        Vec::new(),
        None,
        Some("running".to_string()),
        None,
    );

    assert_eq!(
        thread_id_for_submit(Some("thread-alpha".to_string()), true),
        None
    );
    assert!(!should_auto_select_thread(
        None,
        true,
        false,
        false,
        Some(&stale_threads)
    ));
    assert!(!should_auto_select_thread(
        Some("thread-new"),
        false,
        true,
        false,
        Some(&stale_threads)
    ));
    assert!(thread_resource_matches(
        &new_thread_payload,
        Some("thread-new")
    ));
    assert!(protected_thread_is_listed(
        Some("thread-new"),
        &fresh_threads
    ));
    assert!(!should_auto_select_thread(
        Some("thread-new"),
        false,
        false,
        false,
        Some(&fresh_threads)
    ));
}

fn model(id: &str, wire_model: &str, is_default: bool) -> ModelSummary {
    ModelSummary {
        id: id.to_string(),
        model: wire_model.to_string(),
        display_name: id.to_string(),
        is_default,
        default_reasoning_effort: None,
        supported_reasoning_efforts: Vec::new(),
    }
}

#[test]
fn choose_default_model_uses_default_wire_model() {
    let models = [
        model("catalog-a", "wire-a", false),
        model("catalog-b", "wire-b", true),
    ];

    assert_eq!(choose_default_model(&models).as_deref(), Some("wire-b"));
}

#[test]
fn choose_default_model_prefers_big_pickle_when_available() {
    let models = [
        model("catalog-a", "wire-a", true),
        model("catalog-b", "opencode-zen/big-pickle", false),
    ];

    assert_eq!(
        choose_default_model(&models).as_deref(),
        Some("opencode-zen/big-pickle")
    );
}

#[test]
fn choose_default_model_uses_big_pickle_when_catalog_is_empty() {
    assert_eq!(
        choose_default_model(&[]).as_deref(),
        Some("opencode-zen/big-pickle")
    );
}

#[test]
fn optional_string_discards_blank_values() {
    assert_eq!(optional_string("  ".to_string()), None);
    assert_eq!(
        optional_string(" high ".to_string()).as_deref(),
        Some("high")
    );
}

#[test]
fn project_choices_are_unique_and_recent_first() {
    let conversations = vec![
        ConversationSummary {
            cwd: "/workspace/alpha".to_string(),
            updated_at: 10,
            ..summary("old-alpha")
        },
        ConversationSummary {
            cwd: "/workspace/beta".to_string(),
            updated_at: 30,
            ..summary("beta")
        },
        ConversationSummary {
            cwd: "/workspace/alpha".to_string(),
            updated_at: 40,
            ..summary("new-alpha")
        },
        ConversationSummary {
            cwd: "  ".to_string(),
            updated_at: 50,
            ..summary("no-project")
        },
    ];

    let choices = project_choices_from_conversations(&conversations);

    assert_eq!(choices.len(), 2);
    assert_eq!(choices[0].value, "/workspace/alpha");
    assert_eq!(choices[0].label, "alpha");
    assert_eq!(choices[1].value, "/workspace/beta");
}

#[test]
fn default_new_chat_project_keeps_valid_selection_or_uses_recent_project() {
    let choices = project_choices_from_conversations(&[
        ConversationSummary {
            cwd: "/workspace/alpha".to_string(),
            updated_at: 10,
            ..summary("alpha")
        },
        ConversationSummary {
            cwd: "/workspace/beta".to_string(),
            updated_at: 20,
            ..summary("beta")
        },
    ]);

    assert_eq!(
        default_new_chat_cwd(Some("/workspace/alpha"), &choices).as_deref(),
        Some("/workspace/alpha")
    );
    assert_eq!(
        default_new_chat_cwd(Some("/workspace/missing"), &choices).as_deref(),
        Some("/workspace/beta")
    );
    assert_eq!(
        default_new_chat_cwd(None, &choices).as_deref(),
        Some("/workspace/beta")
    );
}

#[test]
fn blank_effort_defaults_to_medium() {
    assert_eq!(default_effort_if_empty(String::new()), "medium");
    assert_eq!(default_effort_if_empty("  ".to_string()), "medium");
    assert_eq!(default_effort_if_empty("high".to_string()), "high");
}

#[test]
fn new_chat_submit_ignores_stale_selected_thread() {
    assert_eq!(
        thread_id_for_submit(Some("stale-thread".to_string()), true),
        None
    );
    assert_eq!(
        thread_id_for_submit(Some("new-chat".to_string()), false),
        None
    );
    assert_eq!(
        thread_id_for_submit(Some("active-thread".to_string()), false).as_deref(),
        Some("active-thread")
    );
}

#[test]
fn active_submit_routes_to_steer_turn_with_expected_turn() {
    let active_turn = StopTurnAction {
        thread_id: "thread-1".to_string(),
        turn_id: "turn-1".to_string(),
    };
    let attachment = crate::types::UserInput::Image {
        url: "data:image/png;base64,abc".to_string(),
        detail: None,
    };

    let request = steer_request_for_submission(
        Some(&active_turn),
        false,
        "focus on tests",
        std::slice::from_ref(&attachment),
        Some("client-1".to_string()),
    )
    .expect("active submit should steer");

    assert_eq!(request.thread_id, "thread-1");
    assert_eq!(request.expected_turn_id, "turn-1");
    assert_eq!(request.prompt, "focus on tests");
    assert_eq!(request.attachments, [attachment]);
    assert_eq!(request.client_user_message_id.as_deref(), Some("client-1"));
}

#[test]
fn active_turn_steer_race_detects_missing_active_turn() {
    let error = "turn/steer failed: no active turn to steer (code -32600)";

    assert_eq!(
        active_turn_steer_race(error),
        Some(ActiveTurnSteerRace::Missing)
    );
}

#[test]
fn active_turn_steer_race_extracts_actual_turn_id_from_mismatch() {
    let error = "turn/steer failed: expected active turn id `turn-expected` but found `turn-actual` (code -32600)";

    assert_eq!(
        active_turn_steer_race(error),
        Some(ActiveTurnSteerRace::ExpectedTurnMismatch {
            actual_turn_id: "turn-actual".to_string(),
        })
    );
}

#[test]
fn active_submit_does_not_steer_new_chat_or_empty_input() {
    let active_turn = StopTurnAction {
        thread_id: "thread-1".to_string(),
        turn_id: "turn-1".to_string(),
    };

    assert!(steer_request_for_submission(
        Some(&active_turn),
        true,
        "focus",
        &[],
        Some("client-1".to_string()),
    )
    .is_none());
    assert!(steer_request_for_submission(Some(&active_turn), false, "  ", &[], None).is_none());
    assert!(steer_request_for_submission(None, false, "focus", &[], None).is_none());
}

#[test]
fn prompt_submit_cwd_uses_selected_project_only_for_new_chat() {
    assert_eq!(
        cwd_for_prompt_submit(
            Some(NEW_CHAT_THREAD_ID),
            false,
            Some("/existing"),
            Some("/project")
        )
        .as_deref(),
        Some("/project")
    );
    assert_eq!(
        cwd_for_prompt_submit(Some("thread-1"), false, Some("/existing"), Some("/project"))
            .as_deref(),
        Some("/existing")
    );
    assert_eq!(
        cwd_for_prompt_submit(None, true, Some("/existing"), Some("  ")),
        None
    );
}

#[test]
fn composer_draft_key_separates_threads_and_new_chat_projects() {
    assert_eq!(
        composer_draft_key(Some("thread-1"), false, Some("/project"), Some("/existing")),
        "thread:thread-1"
    );
    assert_eq!(
        composer_draft_key(
            Some(NEW_CHAT_THREAD_ID),
            false,
            Some("/project"),
            Some("/existing")
        ),
        "new-chat:/project"
    );
    assert_eq!(
        composer_draft_key(None, true, None, Some("/fallback")),
        "new-chat:/fallback"
    );
    assert_eq!(composer_draft_key(None, false, None, None), "local-fixture");
}

#[test]
fn remove_conversation_from_list_removes_only_matching_thread() {
    let mut conversations = vec![summary("alpha"), summary("beta")];

    assert!(remove_conversation_from_list("alpha", &mut conversations));
    assert_eq!(conversations.len(), 1);
    assert_eq!(conversations[0].id, "beta");
    assert!(!remove_conversation_from_list(
        "missing",
        &mut conversations
    ));
}

#[test]
fn rename_conversation_updates_only_the_target_title() {
    let mut conversations = vec![summary("alpha"), summary("beta")];

    assert!(rename_conversation_in_list(
        "beta",
        "Mobile renamed thread",
        &mut conversations
    ));
    assert_eq!(conversations[0].title, "thread alpha");
    assert_eq!(conversations[1].title, "Mobile renamed thread");
    assert!(!rename_conversation_in_list(
        "beta",
        "Mobile renamed thread",
        &mut conversations
    ));
}

#[test]
fn project_assignment_rehomes_only_the_selected_thread() {
    let conversations = vec![summary("alpha"), summary("beta")];
    let assignments = [("beta".to_string(), "/workspace/jisp".to_string())]
        .into_iter()
        .collect();

    let moved = apply_project_assignments(conversations, &assignments);

    assert_eq!(moved[0].cwd, "/workspace");
    assert_eq!(moved[1].cwd, "/workspace/jisp");
}

#[test]
fn project_assignments_trim_blank_entries_and_stay_bounded() {
    let mut assignments = BTreeMap::new();
    assignments.insert(" alpha ".to_string(), " /workspace/jisp ".to_string());
    assignments.insert(" ".to_string(), "/workspace/ignored".to_string());
    assignments.insert("beta".to_string(), " ".to_string());

    let sanitized = sanitize_thread_project_assignments(&assignments);

    assert_eq!(
        sanitized,
        [("alpha".to_string(), "/workspace/jisp".to_string())]
            .into_iter()
            .collect()
    );
}

#[test]
fn selected_thread_survives_sidebar_page_miss() {
    let first_page = vec![summary("thread-a")];

    assert!(!should_auto_select_thread(
        Some("thread-from-url"),
        false,
        false,
        false,
        Some(&first_page)
    ));
}

#[test]
fn empty_selection_auto_selects_from_loaded_sidebar() {
    let first_page = vec![summary("thread-a")];

    assert!(should_auto_select_thread(
        None,
        false,
        false,
        false,
        Some(&first_page)
    ));
}

#[test]
fn initial_url_thread_overrides_empty_hydrated_selection() {
    assert!(should_apply_initial_url_thread_id(
        None,
        Some("thread-from-url"),
        false
    ));
    assert!(should_apply_initial_url_thread_id(
        Some("other-thread"),
        Some("thread-from-url"),
        false
    ));
}

#[test]
fn active_new_chat_ignores_late_initial_url_thread_sync() {
    assert!(!should_apply_initial_url_thread_id(
        None,
        Some("thread-from-url"),
        true
    ));
    assert!(!should_apply_initial_url_thread_id(
        Some("new-chat"),
        Some("thread-from-url"),
        false
    ));
}

#[test]
fn initial_url_thread_parses_location_search_with_question_mark() {
    assert_eq!(
        thread_id_from_search("?thread=019f2fac-a0b6-7193-bfc8-0b24225cdfa8&x=1").as_deref(),
        Some("019f2fac-a0b6-7193-bfc8-0b24225cdfa8")
    );
    assert_eq!(
        thread_id_from_search("thread=019f2fac-a0b6-7193-bfc8-0b24225cdfa8").as_deref(),
        Some("019f2fac-a0b6-7193-bfc8-0b24225cdfa8")
    );
}

#[test]
fn route_parses_thread_path_before_legacy_query() {
    let route =
        route_from_path_and_search("/c/019f4266-50c9-73d0-a93d-4d885e1970e7", "?thread=legacy");

    assert_eq!(
        route.thread_id.as_deref(),
        Some("019f4266-50c9-73d0-a93d-4d885e1970e7")
    );
    assert_eq!(route.replay, None);
}

#[test]
fn route_keeps_legacy_thread_query_fallback() {
    let route = route_from_path_and_search("/", "?thread=legacy-thread");

    assert_eq!(route.thread_id.as_deref(), Some("legacy-thread"));
    assert_eq!(route.replay, None);
}

#[test]
fn route_parses_replay_name_and_speed() {
    let route = route_from_path_and_search("/replay/thread-demo", "?speed=1.5");

    assert_eq!(route.thread_id.as_deref(), Some("thread-demo"));
    assert_eq!(route.thread_id, Some(replay_thread_id("thread-demo")));
    assert_eq!(
        route.replay,
        Some(ReplayRoute {
            name: "thread-demo".to_string(),
            speed: 1.5,
            error: None,
        })
    );
}

#[test]
fn route_defaults_invalid_replay_speed_to_one() {
    let route = route_from_path_and_search("/replay/thread-demo", "?speed=0");

    assert_eq!(
        route.replay,
        Some(ReplayRoute {
            name: "thread-demo".to_string(),
            speed: 1.0,
            error: None,
        })
    );
}

#[test]
fn route_keeps_missing_replay_name_on_replay_screen() {
    let route = route_from_path_and_search("/replay", "");

    assert_eq!(route.thread_id.as_deref(), Some("missing-replay"));
    assert_eq!(
        route.replay,
        Some(ReplayRoute {
            name: "missing-replay".to_string(),
            speed: 1.0,
            error: Some("Replay URL is missing a replay name.".to_string()),
        })
    );
}

#[test]
fn route_keeps_malformed_replay_path_on_replay_screen() {
    let route = route_from_path_and_search("/replay/thread-demo/extra", "?speed=2");

    assert_eq!(route.thread_id.as_deref(), Some("thread-demo"));
    assert_eq!(
        route.replay,
        Some(ReplayRoute {
            name: "thread-demo".to_string(),
            speed: 2.0,
            error: Some("Invalid replay route: /replay/thread-demo/extra".to_string()),
        })
    );
}

#[test]
fn thread_url_sync_keeps_replay_route() {
    assert_eq!(
        thread_url_for_selection("/replay/thread-demo", "?speed=1", Some("thread-demo")),
        None
    );
    assert_eq!(
        thread_url_for_selection("/replay", "", Some("thread-demo")),
        None
    );
    assert_eq!(
        thread_url_for_selection("/replay/thread-demo/extra", "", Some("thread-demo")),
        None
    );
}

#[test]
fn thread_url_sync_pushes_conversation_route() {
    assert_eq!(
        thread_url_for_selection("/", "", Some("thread-1")).as_deref(),
        Some("/c/thread-1")
    );
    assert_eq!(
        thread_url_for_selection("/c/thread-1", "", Some("thread-1")),
        None
    );
    assert_eq!(
        thread_url_for_selection("/c/thread-1", "", Some(NEW_CHAT_THREAD_ID)).as_deref(),
        Some("/")
    );
}

#[test]
fn initial_url_thread_ignores_empty_or_current_selection() {
    assert!(!should_apply_initial_url_thread_id(None, None, false));
    assert!(!should_apply_initial_url_thread_id(None, Some("  "), false));
    assert!(!should_apply_initial_url_thread_id(
        Some("thread-from-url"),
        Some("thread-from-url"),
        false
    ));
}

#[test]
fn live_refresh_continues_when_user_switches_threads() {
    assert!(live_refresh_should_continue(
        "thread-new",
        Some("thread-new")
    ));
    assert!(live_refresh_should_continue(
        "thread-new",
        Some("thread-beta")
    ));
    assert!(live_refresh_should_continue("thread-new", None));
    assert!(!live_refresh_should_continue(" ", Some("thread-beta")));
}

#[test]
fn top_app_notice_is_disabled() {
    assert!(top_app_notice().is_none());
}

#[test]
fn local_lifecycle_notices_are_appended_to_selected_thread_only() {
    let turns = vec![Turn {
        user_message: Some("hello".to_string()),
        user_inputs: Vec::new(),
        items: Vec::new(),
        turn_id: Some("turn-1".to_string()),
        status: None,
        work_duration_ms: None,
        active_started_at_ms: None,
    }];
    let notices = vec![
        LocalLifecycleNotice {
            thread_id: "thread-1".to_string(),
            item: ThreadItem::LifecycleNotice {
                id: "notice-1".to_string(),
                text: "Model changed to gpt-5".to_string(),
            },
        },
        LocalLifecycleNotice {
            thread_id: "thread-2".to_string(),
            item: ThreadItem::LifecycleNotice {
                id: "notice-2".to_string(),
                text: "Model changed to gpt-4".to_string(),
            },
        },
    ];

    let updated = append_local_lifecycle_notices(turns, Some("thread-1"), &notices);

    assert_eq!(updated.len(), 2);
    assert_eq!(updated[1].items.len(), 1);
    assert!(matches!(
        &updated[1].items[0],
        ThreadItem::LifecycleNotice { text, .. } if text == "Model changed to gpt-5"
    ));
}

#[test]
fn local_lifecycle_notices_do_not_replace_empty_new_chat() {
    let notices = vec![LocalLifecycleNotice {
        thread_id: "new-chat".to_string(),
        item: ThreadItem::LifecycleNotice {
            id: "notice-1".to_string(),
            text: "Model changed to gpt-5".to_string(),
        },
    }];

    assert!(append_local_lifecycle_notices(Vec::new(), Some("new-chat"), &notices).is_empty());
}

#[derive(Default)]
struct FakeThreadResource {
    restarts: usize,
}

impl ThreadResourceRefresh for FakeThreadResource {
    fn refresh_thread(&mut self) {
        self.restarts += 1;
    }
}

#[test]
fn live_refresh_tick_restarts_thread_resource() {
    let mut resource = FakeThreadResource::default();

    restart_thread_resource(&mut resource);

    assert_eq!(resource.restarts, 1);
}

#[test]
fn live_stream_refresh_plan_reads_snapshot_once_for_terminal_frame() {
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "turn/completed".to_string(),
            params: json!({"threadId": "thread-new"}),
        }],
        closed: true,
        error: None,
    };

    let plan = live_stream_refresh_plan(&response);

    assert!(plan.refresh_snapshot);
    assert!(plan.stop_stream);
}

#[test]
fn live_stream_close_after_delta_applies_delta_then_requests_snapshot_recovery() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hello".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "item/agentMessage/delta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "agent-1",
                "delta": "partial answer"
            }),
        }],
        closed: true,
        error: None,
    };

    assert!(live_stream_frame_applies_locally(&response.frames[0]));
    assert!(apply_live_stream_frames_to_snapshot(
        &mut snapshot,
        &response.frames
    ));
    let plan = live_stream_refresh_plan(&response);

    assert!(plan.refresh_snapshot);
    assert!(plan.stop_stream);
    assert_eq!(snapshot.turns.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "agent-1" && text == "partial answer"
    ));
}

#[test]
fn live_stream_snapshot_recovery_replaces_partial_closed_stream_state() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hello".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "item/agentMessage/delta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "agent-1",
                "delta": "partial answer"
            }),
        }],
        closed: true,
        error: None,
    };

    assert!(apply_live_stream_frames_to_snapshot(
        &mut snapshot,
        &response.frames
    ));
    let plan = live_stream_refresh_plan(&response);
    assert!(plan.refresh_snapshot);
    assert!(plan.stop_stream);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { text, .. } if text == "partial answer"
    ));

    snapshot = live_thread_snapshot_from_response(
        "thread-1",
        AppServerThreadResponse {
            title: Some("Thread".to_string()),
            turns: vec![Turn {
                user_message: Some("hello".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "final answer".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-1".to_string()),
                status: Some("completed".to_string()),
                work_duration_ms: Some(2_000),
                active_started_at_ms: None,
            }],
            error: None,
            status: Some("idle".to_string()),
            cwd: Some("/repo".to_string()),
        },
        None,
    );

    let (_, turns, error, status, cwd) =
        live_snapshot_for_selected(Some(&snapshot), Some("thread-1")).unwrap();
    assert_eq!(error, None);
    assert_eq!(status.as_deref(), Some("idle"));
    assert_eq!(cwd.as_deref(), Some("/repo"));
    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].status.as_deref(), Some("completed"));
    assert_eq!(turns[0].work_duration_ms, Some(2_000));
    assert_eq!(turns[0].active_started_at_ms, None);
    assert!(matches!(
        &turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "agent-1" && text == "final answer"
    ));
}

#[test]
fn live_stream_idle_status_without_turn_completed_converges_via_snapshot() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hello".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "partial answer".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "thread/status/changed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "status": {"type": "idle"}
            }),
        }],
        closed: false,
        error: None,
    };

    assert!(apply_live_stream_frames_to_snapshot(
        &mut snapshot,
        &response.frames
    ));
    let plan = live_stream_refresh_plan(&response);
    assert!(plan.refresh_snapshot);
    assert!(!plan.stop_stream);
    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns[0].status, None);
    assert_eq!(snapshot.turns[0].active_started_at_ms, Some(1));

    snapshot = live_thread_snapshot_from_response(
        "thread-1",
        AppServerThreadResponse {
            title: Some("Thread".to_string()),
            turns: vec![Turn {
                user_message: Some("hello".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "final answer".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-1".to_string()),
                status: Some("completed".to_string()),
                work_duration_ms: Some(2_000),
                active_started_at_ms: None,
            }],
            error: None,
            status: Some("idle".to_string()),
            cwd: Some("/repo".to_string()),
        },
        None,
    );

    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns[0].status.as_deref(), Some("completed"));
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "agent-1" && text == "final answer"
    ));
}

#[test]
fn live_thread_snapshot_refresh_preserves_existing_steering_message_when_server_lags() {
    let previous = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hello".to_string()),
            user_inputs: Vec::new(),
            items: vec![
                ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "partial answer".to_string(),
                    phase: None,
                },
                ThreadItem::SteeringUserMessage {
                    id: "steer-1".to_string(),
                    restore_message_id: "restore-1".to_string(),
                    content: vec![UserInput::Text {
                        text: "change course".to_string(),
                        text_elements: Vec::new(),
                    }],
                },
            ],
            turn_id: Some("turn-1".to_string()),
            status: Some("completed".to_string()),
            work_duration_ms: Some(2_000),
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let merged = live_thread_snapshot_from_response(
        "thread-1",
        AppServerThreadResponse {
            title: Some("Thread".to_string()),
            turns: vec![Turn {
                user_message: Some("hello".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "final answer".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-1".to_string()),
                status: Some("completed".to_string()),
                work_duration_ms: Some(2_000),
                active_started_at_ms: None,
            }],
            error: None,
            status: Some("idle".to_string()),
            cwd: Some("/repo".to_string()),
        },
        Some(&previous),
    );

    assert!(matches!(
        &merged.turns[0].items[1],
        ThreadItem::SteeringUserMessage { id, restore_message_id, .. }
            if id == "steer-1" && restore_message_id == "restore-1"
    ));
}

#[test]
fn live_thread_snapshot_refresh_attaches_previous_steering_message_to_last_turn_when_ids_shift() {
    let previous = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hello".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::SteeringUserMessage {
                id: "steer-1".to_string(),
                restore_message_id: "restore-1".to_string(),
                content: vec![UserInput::Text {
                    text: "change course".to_string(),
                    text_elements: Vec::new(),
                }],
            }],
            turn_id: Some("turn-1".to_string()),
            status: Some("completed".to_string()),
            work_duration_ms: Some(2_000),
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let merged = live_thread_snapshot_from_response(
        "thread-1",
        AppServerThreadResponse {
            title: Some("Thread".to_string()),
            turns: vec![Turn {
                user_message: Some("hello".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "final answer".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-2".to_string()),
                status: Some("completed".to_string()),
                work_duration_ms: Some(2_000),
                active_started_at_ms: None,
            }],
            error: None,
            status: Some("idle".to_string()),
            cwd: Some("/repo".to_string()),
        },
        Some(&previous),
    );

    assert!(matches!(
        &merged.turns[0].items[1],
        ThreadItem::SteeringUserMessage { id, restore_message_id, .. }
            if id == "steer-1" && restore_message_id == "restore-1"
    ));
}

#[test]
fn live_thread_snapshot_refresh_preserves_previous_steering_message_even_if_other_turn_has_one() {
    let previous = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![
            Turn {
                user_message: Some("hello".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::SteeringUserMessage {
                    id: "steer-1".to_string(),
                    restore_message_id: "restore-1".to_string(),
                    content: vec![UserInput::Text {
                        text: "change course".to_string(),
                        text_elements: Vec::new(),
                    }],
                }],
                turn_id: Some("turn-1".to_string()),
                status: Some("completed".to_string()),
                work_duration_ms: Some(2_000),
                active_started_at_ms: None,
            },
            Turn {
                user_message: Some("other".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::SteeringUserMessage {
                    id: "steer-2".to_string(),
                    restore_message_id: "restore-2".to_string(),
                    content: vec![UserInput::Text {
                        text: "stay here".to_string(),
                        text_elements: Vec::new(),
                    }],
                }],
                turn_id: Some("turn-2".to_string()),
                status: Some("completed".to_string()),
                work_duration_ms: Some(2_000),
                active_started_at_ms: None,
            },
        ],
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let merged = live_thread_snapshot_from_response(
        "thread-1",
        AppServerThreadResponse {
            title: Some("Thread".to_string()),
            turns: vec![
                Turn {
                    user_message: Some("hello".to_string()),
                    user_inputs: Vec::new(),
                    items: vec![ThreadItem::AgentMessage {
                        id: "agent-1".to_string(),
                        text: "final answer".to_string(),
                        phase: None,
                    }],
                    turn_id: Some("turn-1".to_string()),
                    status: Some("completed".to_string()),
                    work_duration_ms: Some(2_000),
                    active_started_at_ms: None,
                },
                Turn {
                    user_message: Some("other".to_string()),
                    user_inputs: Vec::new(),
                    items: vec![ThreadItem::SteeringUserMessage {
                        id: "steer-2".to_string(),
                        restore_message_id: "restore-2".to_string(),
                        content: vec![UserInput::Text {
                            text: "stay here".to_string(),
                            text_elements: Vec::new(),
                        }],
                    }],
                    turn_id: Some("turn-2".to_string()),
                    status: Some("completed".to_string()),
                    work_duration_ms: Some(2_000),
                    active_started_at_ms: None,
                },
            ],
            error: None,
            status: Some("idle".to_string()),
            cwd: Some("/repo".to_string()),
        },
        Some(&previous),
    );

    assert!(matches!(
        &merged.turns[0].items[1],
        ThreadItem::SteeringUserMessage { id, restore_message_id, .. }
            if id == "steer-1" && restore_message_id == "restore-1"
    ));
}

#[test]
fn live_thread_snapshot_refresh_attaches_steering_message_to_matching_turn_not_just_last() {
    let previous = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![
            Turn {
                user_message: Some("first".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::SteeringUserMessage {
                    id: "steer-1".to_string(),
                    restore_message_id: "restore-1".to_string(),
                    content: vec![UserInput::Text {
                        text: "change course".to_string(),
                        text_elements: Vec::new(),
                    }],
                }],
                turn_id: Some("turn-1".to_string()),
                status: Some("completed".to_string()),
                work_duration_ms: Some(2_000),
                active_started_at_ms: None,
            },
            Turn {
                user_message: Some("second".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-2".to_string(),
                    text: "later answer".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-2".to_string()),
                status: Some("completed".to_string()),
                work_duration_ms: Some(1_000),
                active_started_at_ms: None,
            },
        ],
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let merged = live_thread_snapshot_from_response(
        "thread-1",
        AppServerThreadResponse {
            title: Some("Thread".to_string()),
            turns: vec![
                Turn {
                    user_message: Some("first".to_string()),
                    user_inputs: Vec::new(),
                    items: vec![ThreadItem::AgentMessage {
                        id: "agent-1".to_string(),
                        text: "final answer".to_string(),
                        phase: None,
                    }],
                    turn_id: Some("turn-1b".to_string()),
                    status: Some("completed".to_string()),
                    work_duration_ms: Some(2_000),
                    active_started_at_ms: None,
                },
                Turn {
                    user_message: Some("second".to_string()),
                    user_inputs: Vec::new(),
                    items: vec![ThreadItem::AgentMessage {
                        id: "agent-2".to_string(),
                        text: "later answer".to_string(),
                        phase: None,
                    }],
                    turn_id: Some("turn-2".to_string()),
                    status: Some("completed".to_string()),
                    work_duration_ms: Some(1_000),
                    active_started_at_ms: None,
                },
            ],
            error: None,
            status: Some("idle".to_string()),
            cwd: Some("/repo".to_string()),
        },
        Some(&previous),
    );

    assert!(matches!(
        &merged.turns[0].items[1],
        ThreadItem::SteeringUserMessage { id, restore_message_id, .. }
            if id == "steer-1" && restore_message_id == "restore-1"
    ));
    assert!(merged.turns[1]
        .items
        .iter()
        .all(|item| !matches!(item, ThreadItem::SteeringUserMessage { .. })));
}

#[test]
fn live_stream_refresh_plan_ignores_empty_open_tick() {
    let response = AppServerStreamResponse {
        frames: Vec::new(),
        closed: false,
        error: None,
    };

    let plan = live_stream_refresh_plan(&response);

    assert!(!plan.refresh_snapshot);
    assert!(!plan.stop_stream);
}

#[test]
fn live_stream_refresh_plan_ignores_unknown_non_terminal_frames() {
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "remoteControl/status/changed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "status": "connected"
            }),
        }],
        closed: false,
        error: None,
    };

    let plan = live_stream_refresh_plan(&response);

    assert!(!plan.refresh_snapshot);
    assert!(!plan.stop_stream);
}

#[test]
fn live_stream_refresh_plan_treats_turn_completed_as_local_frame() {
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "turn/completed".to_string(),
            params: json!({
                "threadId": "thread-new",
                "turn": {"id": "turn-1", "status": "completed"}
            }),
        }],
        closed: false,
        error: None,
    };

    let plan = live_stream_refresh_plan(&response);

    assert!(!plan.refresh_snapshot);
    assert!(!plan.stop_stream);
}

#[test]
fn live_stream_refresh_plan_refreshes_but_keeps_stream_open_on_idle_thread_status() {
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "thread/status/changed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "status": {"type": "idle"}
            }),
        }],
        closed: false,
        error: None,
    };

    let plan = live_stream_refresh_plan(&response);

    assert!(plan.refresh_snapshot);
    assert!(!plan.stop_stream);
}

#[test]
fn live_stream_refresh_plan_stops_on_system_error_thread_status() {
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "thread/status/changed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "status": {"type": "systemError"}
            }),
        }],
        closed: false,
        error: None,
    };

    let plan = live_stream_refresh_plan(&response);

    assert!(plan.refresh_snapshot);
    assert!(plan.stop_stream);
}

#[test]
fn live_stream_refresh_plan_keeps_stream_open_for_running_thread_status() {
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "thread/status/changed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "status": {"type": "active"}
            }),
        }],
        closed: false,
        error: None,
    };

    let plan = live_stream_refresh_plan(&response);

    assert!(!plan.refresh_snapshot);
    assert!(!plan.stop_stream);
}

#[test]
fn live_stream_response_yields_render_for_visible_delta() {
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "item/agentMessage/delta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "agent-1",
                "delta": "line one\n"
            }),
        }],
        closed: false,
        error: None,
    };

    assert!(live_stream_response_needs_render_yield(&response));
}

#[test]
fn live_stream_response_does_not_yield_render_for_status_only_frame() {
    let response = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "thread/status/changed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "status": {"type": "active"}
            }),
        }],
        closed: false,
        error: None,
    };

    assert!(!live_stream_response_needs_render_yield(&response));
}

#[test]
fn completed_submit_frames_end_live_refresh() {
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "item/completed".to_string(),
            params: json!({"item": {"id": "agent-1"}}),
        },
        AppServerPushedFrame {
            id: None,
            method: "turn/completed".to_string(),
            params: json!({"turn": {"id": "turn-1", "status": "completed"}}),
        },
    ];

    assert!(stream_frames_end_turn(&frames));
}

#[test]
fn live_stream_turn_completed_clears_active_status_after_answer_item() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "turn/started".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turn": {"id": "turn-1", "status": "inProgress"}
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "item": {
                    "id": "msg-1",
                    "type": "agentMessage",
                    "text": "Yes. What do you need?"
                }
            }),
        },
    ];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));
    assert_eq!(snapshot.status.as_deref(), Some("active"));
    assert!(snapshot.turns[0].active_started_at_ms.is_some());
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "msg-1" && text == "Yes. What do you need?"
    ));

    let completed = AppServerPushedFrame {
        id: None,
        method: "turn/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {
                "id": "turn-1",
                "status": "completed",
                "durationMs": 91_000
            }
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &completed
    ));
    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns[0].status, None);
    assert_eq!(snapshot.turns[0].work_duration_ms, Some(91_000));
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);

    let late_delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "msg-1",
            "delta": " late"
        }),
    };

    assert!(!apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &late_delta
    ));
    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "msg-1" && text == "Yes. What do you need?"
    ));
}

#[test]
fn live_stream_turn_started_sets_active_status_before_items() {
    // Upstream TUI keeps a visible "Working" status immediately after turn start:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L512-L535
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: None,
        cwd: Some("/repo".to_string()),
    };
    let started = AppServerPushedFrame {
        id: None,
        method: "turn/started".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {"id": "turn-1", "status": "inProgress"}
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &started));

    assert_eq!(snapshot.status.as_deref(), Some("active"));
    assert_eq!(snapshot.turns.len(), 1);
    assert_eq!(snapshot.turns[0].turn_id.as_deref(), Some("turn-1"));
    assert!(snapshot.turns[0].active_started_at_ms.is_some());
    assert!(snapshot.turns[0].items.is_empty());
}

#[test]
fn live_stream_item_completed_keeps_turn_active_until_turn_completed() {
    // Upstream TUI renders the answer item but keeps "Working" until TurnCompleted:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L537-L578
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hi".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let item_completed = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "msg-1",
                "type": "agentMessage",
                "text": "Yes. What do you need?"
            }
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &item_completed
    ));

    assert_eq!(snapshot.status.as_deref(), Some("active"));
    assert!(snapshot.turns[0].active_started_at_ms.is_some());
    assert_eq!(snapshot.turns[0].status, None);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "msg-1" && text == "Yes. What do you need?"
    ));
}

#[test]
fn live_stream_item_completed_before_turn_started_creates_active_turn() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let item_completed = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "msg-1",
                "type": "agentMessage",
                "text": "Arrived before turn start"
            }
        }),
    };

    assert!(live_stream_frame_applies_locally(&item_completed));
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![item_completed.clone()],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &item_completed
    ));

    assert_eq!(snapshot.turns.len(), 1);
    assert_eq!(snapshot.turns[0].turn_id.as_deref(), Some("turn-1"));
    assert!(snapshot.turns[0].active_started_at_ms.is_some());
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "msg-1" && text == "Arrived before turn start"
    ));

    let completed = AppServerPushedFrame {
        id: None,
        method: "turn/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {"id": "turn-1", "status": "completed", "durationMs": 1_234}
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &completed
    ));
    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
    assert_eq!(snapshot.turns[0].work_duration_ms, Some(1_234));
}

#[test]
fn live_stream_duplicate_item_completion_updates_same_item_without_duplicate() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hi".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let completed = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "msg-1",
                "type": "agentMessage",
                "text": "final answer"
            }
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &completed
    ));
    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &completed
    ));

    assert_eq!(snapshot.turns[0].items.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "msg-1" && text == "final answer"
    ));
}

#[test]
fn live_stream_turn_completed_without_items_preserves_streamed_answer() {
    // App-server resume tests keep in-flight streams alive across resume and complete later:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/app-server/tests/suite/v2/thread_resume.rs#L2502-L2595
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("continue".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "streamed before completion".to_string(),
                phase: Some("finalAnswer".to_string()),
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let completed = AppServerPushedFrame {
        id: None,
        method: "turn/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {"id": "turn-1", "status": "completed"}
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &completed
    ));

    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, phase }
            if id == "agent-1"
                && text == "streamed before completion"
                && phase.as_deref() == Some("finalAnswer")
    ));
}

#[test]
fn live_stream_delta_updates_latest_active_thread_read_turn() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("continue".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "LIVE_".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: Some("inProgress".to_string()),
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("inProgress".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "agent-1",
            "delta": "SUBMIT"
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &delta));

    assert_eq!(snapshot.status.as_deref(), Some("inProgress"));
    assert!(snapshot.turns[0].active_started_at_ms.is_some());
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-1" && text == "LIVE_SUBMIT"
    ));
}

#[test]
fn live_stream_delta_updates_latest_running_thread_read_turn_without_turn_status() {
    let turn_id = "turn-thread-alpha-e2e-0";
    let item_id = format!("agent-{turn_id}");
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-alpha-e2e".to_string(),
        title: Some("Alpha".to_string()),
        turns: vec![Turn {
            user_message: Some("continue".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: item_id.clone(),
                text: "LIVE_".to_string(),
                phase: None,
            }],
            turn_id: Some(turn_id.to_string()),
            status: None,
            work_duration_ms: Some(100),
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("running".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-alpha-e2e",
            "turnId": turn_id,
            "itemId": item_id,
            "delta": "SUBMIT"
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &delta));

    assert_eq!(snapshot.status.as_deref(), Some("running"));
    assert!(snapshot.turns[0].active_started_at_ms.is_some());
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "agent-turn-thread-alpha-e2e-0" && text == "LIVE_SUBMIT"
    ));
}

#[test]
fn live_stream_delta_updates_latest_idle_thread_read_empty_turn_without_duration() {
    let turn_id = "turn-thread-alpha-e2e-0";
    let item_id = format!("agent-{turn_id}");
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-alpha-e2e".to_string(),
        title: Some("Alpha".to_string()),
        turns: vec![Turn {
            user_message: Some("live submit e2e prompt".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some(turn_id.to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-alpha-e2e",
            "turnId": turn_id,
            "itemId": item_id,
            "delta": "LIVE_SUBMIT"
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &delta));

    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert!(snapshot.turns[0].active_started_at_ms.is_some());
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "agent-turn-thread-alpha-e2e-0" && text == "LIVE_SUBMIT"
    ));
}

#[test]
fn live_stream_delta_ignores_latest_idle_empty_turn_with_duration() {
    let turn_id = "turn-thread-alpha-e2e-0";
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-alpha-e2e".to_string(),
        title: Some("Alpha".to_string()),
        turns: vec![Turn {
            user_message: Some("live submit e2e prompt".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some(turn_id.to_string()),
            status: None,
            work_duration_ms: Some(100),
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-alpha-e2e",
            "turnId": turn_id,
            "itemId": format!("agent-{turn_id}"),
            "delta": "LIVE_SUBMIT"
        }),
    };

    assert!(!apply_live_stream_frame_to_snapshot(&mut snapshot, &delta));

    assert!(snapshot.turns[0].items.is_empty());
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
}

#[test]
fn live_stream_turn_completed_before_final_item_still_accepts_completion() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("continue".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "streamed".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let turn_completed = AppServerPushedFrame {
        id: None,
        method: "turn/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {"id": "turn-1", "status": "completed", "durationMs": 2_345}
        }),
    };

    assert!(live_stream_frame_applies_locally(&turn_completed));
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![turn_completed.clone()],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &turn_completed
    ));
    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
    assert_eq!(snapshot.turns[0].work_duration_ms, Some(2_345));

    let item_completed = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "agent-1",
                "type": "agentMessage",
                "text": "final text"
            }
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &item_completed
    ));
    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-1" && text == "final text"
    ));
}

#[test]
fn live_stream_user_message_completion_updates_prompt_without_duplicate_item() {
    // Ported from upstream TUI no-duplicate prompt behavior:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L474-L511
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("Hi, are you there?".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let completed = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "user-1",
                "type": "userMessage",
                "content": [{"type": "text", "text": "Hi, are you there?"}]
            }
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &completed
    ));

    assert_eq!(
        snapshot.turns[0].user_message.as_deref(),
        Some("Hi, are you there?")
    );
    assert_eq!(snapshot.turns[0].user_inputs.len(), 1);
    assert!(snapshot.turns[0].items.is_empty());
}

#[test]
fn live_stream_failed_turn_completed_preserves_failed_status() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("try".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frame = AppServerPushedFrame {
        id: None,
        method: "turn/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {
                "id": "turn-1",
                "status": "failed",
                "durationMs": 2_500,
                "error": {"message": "permission denied"}
            }
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &frame));

    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns[0].status.as_deref(), Some("failed"));
    assert_eq!(snapshot.turns[0].work_duration_ms, Some(2_500));
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
}

#[test]
fn live_stream_retry_error_keeps_turn_active_for_followup_delta() {
    // Ported from upstream stream-recovery status behavior:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L1039-L1096
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("try".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let retrying = AppServerPushedFrame {
        id: None,
        method: "error".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "error": {"message": "Reconnecting... 1/5"},
            "willRetry": true
        }),
    };
    let delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "agent-1",
            "delta": "hello"
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &retrying
    ));

    assert_eq!(snapshot.status.as_deref(), Some("active"));
    assert_eq!(snapshot.turns[0].status, None);
    assert!(snapshot.turns[0].active_started_at_ms.is_some());
    assert!(snapshot.turns[0].items.is_empty());

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &delta));
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-1" && text == "hello"
    ));
}

#[test]
fn live_stream_failed_turn_consolidates_streamed_answer() {
    // Ported from upstream TUI failed-turn stream consolidation:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L1005-L1036
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("apply patch".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "agent-1",
            "delta": "```diff\n+ streamed patch\n```\n"
        }),
    };
    let error = AppServerPushedFrame {
        id: None,
        method: "error".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "error": {"message": "stream disconnected before completion"},
            "willRetry": false
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &delta));
    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &error));

    assert_eq!(snapshot.turns[0].status.as_deref(), Some("failed"));
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "agent-1" && text.contains("streamed patch")
    ));
    assert!(matches!(
        &snapshot.turns[0].items[1],
        ThreadItem::Raw { id, label, data }
            if id.as_deref() == Some("live-error:turn-1")
                && label == "error"
                && data["message"] == "stream disconnected before completion"
    ));
}

#[test]
fn live_stream_agent_delta_updates_snapshot_before_completion() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "turn/started".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turn": {"id": "turn-new"}
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/agentMessage/delta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-new",
                "itemId": "agent-1",
                "delta": "hel"
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/agentMessage/delta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-new",
                "itemId": "agent-1",
                "delta": "lo"
            }),
        },
    ];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert_eq!(snapshot.turns.len(), 1);
    assert_eq!(snapshot.turns[0].turn_id.as_deref(), Some("turn-new"));
    assert_eq!(snapshot.turns[0].items.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-1" && text == "hello"
    ));
}

#[test]
fn live_stream_agent_delta_updates_snapshot_after_each_chunk() {
    // Mirrors upstream's per-delta stream contract:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/sdk/python/tests/test_app_server_streaming.py#L76-L111
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let first = vec![AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-new",
            "itemId": "agent-1",
            "delta": "hel"
        }),
    }];
    let second = vec![AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-new",
            "itemId": "agent-1",
            "delta": "lo"
        }),
    }];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &first));
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { text, .. } if text == "hel"
    ));

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &second));
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { text, .. } if text == "hello"
    ));
}

#[test]
fn live_stream_oss_story_fixture_deltas_update_snapshot_before_completion() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let started = AppServerPushedFrame {
        id: None,
        method: "turn/started".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {"id": "turn-oss-story", "status": "inProgress"}
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &started));

    // Deltas copied from upstream oss-story fixture:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/tests/fixtures/oss-story.jsonl#L731-L774
    let deltas = [
        ("Hello", "Hello"),
        ("!", "Hello!"),
        (" How", "Hello! How"),
        (" can", "Hello! How can"),
        (" I", "Hello! How can I"),
        (" help", "Hello! How can I help"),
        (" you", "Hello! How can I help you"),
        (" today", "Hello! How can I help you today"),
        ("?", "Hello! How can I help you today?"),
    ];

    for (delta, expected_text) in deltas {
        let frame = AppServerPushedFrame {
            id: None,
            method: "item/agentMessage/delta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-oss-story",
                "itemId": "agent-oss-story",
                "delta": delta
            }),
        };

        assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &frame));
        assert_eq!(snapshot.turns.len(), 1);
        assert_eq!(snapshot.turns[0].turn_id.as_deref(), Some("turn-oss-story"));
        assert!(snapshot.turns[0].active_started_at_ms.is_some());
        assert_eq!(snapshot.status.as_deref(), Some("active"));
        assert!(matches!(
            &snapshot.turns[0].items[0],
            ThreadItem::AgentMessage { id, text, .. }
                if id == "agent-oss-story" && text == expected_text
        ));
    }

    assert_eq!(snapshot.turns[0].items.len(), 1);

    let completed_item = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-oss-story",
            "item": {
                "id": "agent-oss-story",
                "type": "agentMessage",
                "text": "Hello! How can I help you today?"
            }
        }),
    };
    let completed_turn = AppServerPushedFrame {
        id: None,
        method: "turn/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {"id": "turn-oss-story", "status": "completed"}
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &completed_item
    ));
    assert_eq!(snapshot.turns[0].items.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. }
            if id == "agent-oss-story" && text == "Hello! How can I help you today?"
    ));

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &completed_turn
    ));
    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert!(snapshot.turns[0].active_started_at_ms.is_none());
}

#[test]
fn live_stream_oss_story_reasoning_status_stays_collapsed_thinking_before_completion() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let started = AppServerPushedFrame {
        id: None,
        method: "turn/started".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {"id": "turn-oss-story", "status": "inProgress"}
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &started));

    // Raw reasoning chunks copied from upstream oss-story fixture:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/tests/fixtures/oss-story.jsonl#L456-L510
    // TUI accumulates these deltas for a Thinking status/header before final history.
    let deltas = [
        ("The", "The"),
        (" user", "The user"),
        (" says", "The user says"),
        (":", "The user says:"),
        (" \"", "The user says: \""),
        ("hello", "The user says: \"hello"),
        ("\".", "The user says: \"hello\"."),
        (" So", "The user says: \"hello\". So"),
        (" they've", "The user says: \"hello\". So they've"),
        (" greeted", "The user says: \"hello\". So they've greeted"),
        (" the", "The user says: \"hello\". So they've greeted the"),
        (
            " assistant",
            "The user says: \"hello\". So they've greeted the assistant",
        ),
        (
            ".",
            "The user says: \"hello\". So they've greeted the assistant.",
        ),
    ];

    for (delta, expected_text) in deltas {
        let frame = AppServerPushedFrame {
            id: None,
            method: "item/reasoning/textDelta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-oss-story",
                "itemId": "reasoning-oss-story",
                "contentIndex": 0,
                "delta": delta
            }),
        };

        assert!(live_stream_frame_applies_locally(&frame));
        assert!(
            !live_stream_refresh_plan(&AppServerStreamResponse {
                frames: vec![frame.clone()],
                closed: false,
                error: None,
            })
            .refresh_snapshot
        );
        assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &frame));
        assert_eq!(snapshot.turns.len(), 1);
        assert_eq!(snapshot.turns[0].turn_id.as_deref(), Some("turn-oss-story"));
        assert!(snapshot.turns[0].active_started_at_ms.is_some());
        assert_eq!(snapshot.status.as_deref(), Some("active"));
        assert!(matches!(
            &snapshot.turns[0].items[0],
            ThreadItem::Reasoning { id, summary, content }
                if id == "reasoning-oss-story"
                    && summary.is_empty()
                    && content == &vec![expected_text.to_string()]
        ));
    }

    assert_eq!(snapshot.turns[0].items.len(), 1);
}

#[test]
fn live_stream_item_completion_replaces_delta_item_without_duplicate() {
    // TUI finalization treats item completion as redundant after visible deltas:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/streaming.rs#L97-L113
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hi".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "item/agentMessage/delta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "agent-1",
                "delta": "draft"
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "item": {
                    "id": "agent-1",
                    "type": "agentMessage",
                    "text": "final"
                }
            }),
        },
    ];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert_eq!(snapshot.turns[0].items.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-1" && text == "final"
    ));
}

#[test]
fn live_stream_reasoning_completion_replaces_delta_with_summary_without_duplicate() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hi".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "item/reasoning/textDelta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "reasoning-1",
                "contentIndex": 0,
                "delta": "raw scratch"
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "item": {
                    "id": "reasoning-1",
                    "type": "reasoning",
                    "summary": ["**Summary**\n\nChecked the repository state."],
                    "content": []
                }
            }),
        },
    ];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert_eq!(snapshot.turns[0].items.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::Reasoning { id, summary, content }
            if id == "reasoning-1"
                && summary == &vec!["**Summary**\n\nChecked the repository state.".to_string()]
                && content.is_empty()
    ));
}

#[test]
fn live_stream_item_started_adds_running_web_search_before_completion() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let started = vec![AppServerPushedFrame {
        id: None,
        method: "item/started".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "web-1",
                "type": "webSearch",
                "query": "",
                "action": {"type": "search", "query": "codex tui"}
            }
        }),
    }];
    let completed = vec![AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "web-1",
                "type": "webSearch",
                "query": "codex tui",
                "action": {"type": "search", "query": "codex tui"}
            }
        }),
    }];

    assert!(apply_live_stream_frames_to_snapshot(
        &mut snapshot,
        &started
    ));
    assert_eq!(snapshot.turns.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::WebSearch { id, status, query, .. }
            if id == "web-1" && status == "running" && query.is_empty()
    ));

    assert!(apply_live_stream_frames_to_snapshot(
        &mut snapshot,
        &completed
    ));
    assert_eq!(snapshot.turns[0].items.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::WebSearch { id, status, query, .. }
            if id == "web-1" && status == "completed" && query == "codex tui"
    ));
}

#[test]
fn live_stream_item_completed_overrides_empty_tool_statuses() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "item/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "item": {
                    "id": "cmd-1",
                    "type": "commandExecution",
                    "command": "true",
                    "aggregatedOutput": "",
                    "durationMs": 15
                }
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "item": {
                    "id": "mcp-1",
                    "type": "mcpToolCall",
                    "server": "docs",
                    "tool": "lookup",
                    "arguments": {"query": "codex"}
                }
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "item": {
                    "id": "dyn-1",
                    "type": "dynamicToolCall",
                    "tool": "custom",
                    "arguments": {}
                }
            }),
        },
    ];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::CommandExecution { id, status, .. }
            if id == "cmd-1" && status == "completed"
    ));
    assert!(matches!(
        &snapshot.turns[0].items[1],
        ThreadItem::McpToolCall { id, status, .. }
            if id == "mcp-1" && status == "completed"
    ));
    assert!(matches!(
        &snapshot.turns[0].items[2],
        ThreadItem::DynamicToolCall { id, status, .. }
            if id == "dyn-1" && status == "completed"
    ));
}

#[test]
fn live_stream_delta_after_snapshot_updates_existing_assistant_message() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("continue".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "Already streamed".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "agent-1",
            "delta": " plus new"
        }),
    }];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert_eq!(snapshot.turns.len(), 1);
    assert_eq!(snapshot.turns[0].items.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-1" && text == "Already streamed plus new"
    ));
    assert!(snapshot.turns[0].active_started_at_ms.is_some());
}

#[test]
fn live_stream_delta_marks_existing_optimistic_turn_active() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("continue".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "agent-1",
            "delta": "live"
        }),
    }];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert!(snapshot.turns[0].active_started_at_ms.is_some());
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-1" && text == "live"
    ));
}

#[test]
fn live_stream_anonymous_delta_after_snapshot_uses_provisional_message() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("continue".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "live-agent-message".to_string(),
                text: "Already streamed".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "delta": " plus anonymous"
        }),
    }];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert_eq!(snapshot.turns.len(), 1);
    assert_eq!(snapshot.turns[0].items.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "live-agent-message" && text == "Already streamed plus anonymous"
    ));
}

#[test]
fn live_stream_frames_for_other_threads_do_not_mutate_snapshot() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hi".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-2",
            "turnId": "turn-2",
            "itemId": "agent-2",
            "delta": "wrong thread"
        }),
    }];

    assert!(!apply_live_stream_frames_to_snapshot(
        &mut snapshot,
        &frames
    ));

    assert_eq!(snapshot.turns.len(), 1);
    assert!(snapshot.turns[0].items.is_empty());
}

#[test]
fn live_stream_malformed_local_frames_are_noops() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("hi".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "item/agentMessage/delta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "agent-1",
                "delta": ""
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1"
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "turn/diff/updated".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1"
            }),
        },
    ];

    assert!(!apply_live_stream_frames_to_snapshot(
        &mut snapshot,
        &frames
    ));

    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns.len(), 1);
    assert!(snapshot.turns[0].items.is_empty());
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
}

#[test]
fn live_stream_delta_for_new_turn_is_not_dropped_by_stale_active_turn() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("old".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-old".to_string(),
                text: "old answer".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-old".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-new",
            "itemId": "agent-new",
            "delta": "new answer"
        }),
    }];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert_eq!(snapshot.turns.len(), 2);
    assert_eq!(snapshot.turns[1].turn_id.as_deref(), Some("turn-new"));
    assert!(snapshot.turns[1].active_started_at_ms.is_some());
    assert!(matches!(
        &snapshot.turns[1].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-new" && text == "new answer"
    ));

    let stale_delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-old",
            "itemId": "agent-old",
            "delta": " stale"
        }),
    };

    assert!(!apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &stale_delta
    ));
    assert_eq!(snapshot.turns.len(), 2);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-old" && text == "old answer"
    ));
}

#[test]
fn live_stream_three_repeated_replies_stay_in_separate_turns() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let prompt = "repeat the coverage prompt";

    for run in 1..=3 {
        let turn_id = format!("turn-{run}");
        let agent_id = format!("agent-{run}");
        let frames = vec![
            AppServerPushedFrame {
                id: None,
                method: "turn/started".to_string(),
                params: json!({
                    "threadId": "thread-1",
                    "turn": {"id": turn_id}
                }),
            },
            AppServerPushedFrame {
                id: None,
                method: "item/updated".to_string(),
                params: json!({
                    "threadId": "thread-1",
                    "turnId": turn_id,
                    "item": {
                        "id": format!("user-{run}"),
                        "type": "userMessage",
                        "content": [{"type": "text", "text": prompt}]
                    }
                }),
            },
            AppServerPushedFrame {
                id: None,
                method: "item/agentMessage/delta".to_string(),
                params: json!({
                    "threadId": "thread-1",
                    "turnId": turn_id,
                    "itemId": agent_id,
                    "delta": format!("reply {run} ")
                }),
            },
            AppServerPushedFrame {
                id: None,
                method: "item/agentMessage/delta".to_string(),
                params: json!({
                    "threadId": "thread-2",
                    "turnId": "foreign-turn",
                    "itemId": "foreign-agent",
                    "delta": "must not leak"
                }),
            },
            AppServerPushedFrame {
                id: None,
                method: "item/agentMessage/delta".to_string(),
                params: json!({
                    "threadId": "thread-1",
                    "turnId": turn_id,
                    "itemId": agent_id,
                    "delta": "draft"
                }),
            },
            AppServerPushedFrame {
                id: None,
                method: "item/completed".to_string(),
                params: json!({
                    "threadId": "thread-1",
                    "turnId": turn_id,
                    "item": {
                        "id": agent_id,
                        "type": "agentMessage",
                        "text": format!("reply {run} final")
                    }
                }),
            },
            AppServerPushedFrame {
                id: None,
                method: "turn/completed".to_string(),
                params: json!({
                    "threadId": "thread-1",
                    "turn": {"id": turn_id, "status": "completed"}
                }),
            },
        ];

        assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));
        assert_eq!(snapshot.turns.len(), run);
    }

    let replies = snapshot
        .turns
        .iter()
        .map(|turn| {
            let message = turn.items.iter().find_map(|item| match item {
                ThreadItem::AgentMessage { text, .. } => Some(text.as_str()),
                _ => None,
            });
            (turn.user_message.as_deref(), message)
        })
        .collect::<Vec<_>>();

    assert_eq!(
        replies,
        vec![
            (Some(prompt), Some("reply 1 final")),
            (Some(prompt), Some("reply 2 final")),
            (Some(prompt), Some("reply 3 final")),
        ]
    );
}

#[test]
fn locally_applied_live_frames_do_not_force_snapshot_refresh() {
    let delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "agent-1",
            "delta": "hello"
        }),
    };
    let completed = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "agent-1",
                "type": "agentMessage",
                "text": "hello"
            }
        }),
    };
    let malformed_completion = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "agent-1"
            }
        }),
    };
    let command_delta = AppServerPushedFrame {
        id: None,
        method: "item/commandExecution/outputDelta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "cmd-1",
            "delta": "stdout"
        }),
    };
    let turn_aborted = AppServerPushedFrame {
        id: None,
        method: "turn/aborted".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {"id": "turn-1", "durationMs": 2_500}
        }),
    };
    let error = AppServerPushedFrame {
        id: None,
        method: "error".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "error": {"message": "permission denied"},
            "willRetry": false
        }),
    };
    let malformed_error = AppServerPushedFrame {
        id: None,
        method: "error".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "error": {}
        }),
    };
    let warning = AppServerPushedFrame {
        id: None,
        method: "guardianWarning".to_string(),
        params: json!({
            "threadId": "thread-1",
            "message": "Automatic approval review denied the requested action."
        }),
    };
    let model_verification = AppServerPushedFrame {
        id: None,
        method: "model/verification".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "verifications": ["trustedAccessForCyber"]
        }),
    };
    let malformed_warning = AppServerPushedFrame {
        id: None,
        method: "configWarning".to_string(),
        params: json!({
            "threadId": "thread-1",
            "details": "missing summary"
        }),
    };

    assert!(live_stream_frame_applies_locally(&delta));
    assert!(live_stream_frame_applies_locally(&completed));
    assert!(!live_stream_frame_applies_locally(&malformed_completion));
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![delta, completed],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![malformed_completion],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(live_stream_frame_applies_locally(&command_delta));
    assert!(live_stream_frame_applies_locally(&turn_aborted));
    assert!(live_stream_frame_applies_locally(&error));
    assert!(!live_stream_frame_applies_locally(&malformed_error));
    assert!(live_stream_frame_applies_locally(&warning));
    assert!(live_stream_frame_applies_locally(&model_verification));
    assert!(!live_stream_frame_applies_locally(&malformed_warning));
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![command_delta],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![turn_aborted],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![error],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![malformed_error],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![warning],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![model_verification],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![malformed_warning],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
}

#[test]
fn live_stream_turn_aborted_marks_turn_interrupted() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("stop".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::Raw {
                id: Some("hook:hook-1".to_string()),
                label: "hook".to_string(),
                data: json!({
                    "status": "started",
                    "run": {"id": "hook-1", "name": "pre-command"}
                }),
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frame = AppServerPushedFrame {
        id: None,
        method: "turn/aborted".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {"id": "turn-1", "durationMs": 2_500}
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &frame));

    assert_eq!(snapshot.turns[0].status.as_deref(), Some("interrupted"));
    assert_eq!(snapshot.turns[0].work_duration_ms, Some(2_500));
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
    // Upstream parity: https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/status_and_layout.rs#L2537-L2560
    assert!(matches!(
        snapshot.turns[0].items.first(),
        Some(ThreadItem::Raw { data, .. }) if data["status"] == "interrupted"
    ));
}

#[test]
fn live_stream_abort_for_closed_old_turn_does_not_interrupt_active_turn() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![
            Turn {
                user_message: Some("old".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-old".to_string(),
                    text: "old answer".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-old".to_string()),
                status: None,
                work_duration_ms: Some(500),
                active_started_at_ms: None,
            },
            Turn {
                user_message: Some("new".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-new".to_string(),
                    text: "new answer".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-new".to_string()),
                status: None,
                work_duration_ms: None,
                active_started_at_ms: Some(1),
            },
        ],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let old_abort = AppServerPushedFrame {
        id: None,
        method: "turn/aborted".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {"id": "turn-old", "durationMs": 900}
        }),
    };

    assert!(live_stream_frame_applies_locally(&old_abort));
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![old_abort.clone()],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(!apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &old_abort
    ));

    assert_eq!(snapshot.status.as_deref(), Some("active"));
    assert_eq!(snapshot.turns[0].status, None);
    assert_eq!(snapshot.turns[0].work_duration_ms, Some(500));
    assert_eq!(snapshot.turns[1].status, None);
    assert_eq!(snapshot.turns[1].active_started_at_ms, Some(1));
    assert!(matches!(
        &snapshot.turns[1].items[0],
        ThreadItem::AgentMessage { id, text, .. } if id == "agent-new" && text == "new answer"
    ));
}

#[test]
fn live_stream_error_marks_turn_failed_and_adds_single_error_item() {
    // Ported from upstream TUI failed-turn error history behavior:
    // https://github.com/openai/codex/blob/4808c162eeb767b389f13b7cb2730f32c8563dba/codex-rs/tui/src/chatwidget/tests/app_server.rs#L941-L1002
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("try".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "partial".to_string(),
                phase: Some("finalAnswer".to_string()),
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let error = AppServerPushedFrame {
        id: None,
        method: "error".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "error": {"message": "permission denied"},
            "willRetry": false
        }),
    };
    let failed_completion = AppServerPushedFrame {
        id: None,
        method: "turn/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turn": {
                "id": "turn-1",
                "status": "failed",
                "durationMs": 2_500,
                "error": {"message": "permission denied"}
            }
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &error));

    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns[0].status.as_deref(), Some("failed"));
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
    assert_eq!(snapshot.turns[0].items.len(), 2);
    assert!(matches!(
        &snapshot.turns[0].items[1],
        ThreadItem::Raw { id, label, data }
            if id.as_deref() == Some("live-error:turn-1")
                && label == "error"
                && data["message"] == "permission denied"
    ));

    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &failed_completion
    ));

    assert_eq!(snapshot.turns[0].status.as_deref(), Some("failed"));
    assert_eq!(snapshot.turns[0].work_duration_ms, Some(2_500));
    assert_eq!(snapshot.turns[0].items.len(), 2);
    assert_eq!(
        snapshot.turns[0]
            .items
            .iter()
            .filter(|item| matches!(item, ThreadItem::Raw { label, .. } if label == "error"))
            .count(),
        1
    );
}

#[test]
fn live_stream_server_overloaded_error_renders_warning_item() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("try".to_string()),
            user_inputs: Vec::new(),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let error = AppServerPushedFrame {
        id: None,
        method: "error".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "error": {
                "message": "server overloaded",
                "codexErrorInfo": "serverOverloaded"
            },
            "willRetry": false
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &error));

    assert_eq!(snapshot.turns[0].status.as_deref(), Some("failed"));
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::Raw { label, data, .. }
            if label == "warning" && data["message"] == "server overloaded"
    ));
}

#[test]
fn live_stream_warning_adds_raw_item_without_starting_turn() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let warning = AppServerPushedFrame {
        id: None,
        method: "configWarning".to_string(),
        params: json!({
            "summary": "Invalid configuration; using defaults.",
            "details": "error loading config: bad config"
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &warning));

    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns.len(), 1);
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
    assert_eq!(snapshot.turns[0].status, None);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::Raw { label, data, .. }
            if label == "warning" && data["message"] == "Invalid configuration; using defaults."
    ));
}

#[test]
fn live_stream_hides_malformed_agent_role_warning() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let warning = AppServerPushedFrame {
        id: None,
        method: "warning".to_string(),
        params: json!({
            "message": "Ignoring malformed agent role definition: agents.explorer.config_file must point to an existing file at /repo/codex-home/agents/explorer.toml: No such file or directory (os error 2)"
        }),
    };

    assert!(!apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &warning
    ));

    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert!(snapshot.turns.is_empty());
}

#[test]
fn live_stream_model_verification_adds_tui_warning_item() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let warning = AppServerPushedFrame {
        id: None,
        method: "model/verification".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "verifications": ["trustedAccessForCyber"]
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &warning));

    assert_eq!(snapshot.status.as_deref(), Some("idle"));
    assert_eq!(snapshot.turns.len(), 1);
    assert_eq!(snapshot.turns[0].active_started_at_ms, None);
    assert_eq!(snapshot.turns[0].status, None);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::Raw { label, data, .. }
            if label == "warning"
                && data["message"]
                    .as_str()
                    .is_some_and(|message| {
                        message.contains("multiple flags for possible cybersecurity risk")
                            && message.contains("extra safety checks are on")
                            && message.contains("Trusted Access for Cyber")
                            && message.contains("https://chatgpt.com/cyber")
                    })
    ));
}

#[test]
fn live_thread_metadata_notifications_update_selected_snapshot() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Old title".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let status = AppServerPushedFrame {
        id: None,
        method: "thread/status/changed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "status": {
                "type": "active",
                "activeFlags": ["waitingOnUserInput"]
            }
        }),
    };
    let rename = AppServerPushedFrame {
        id: None,
        method: "thread/name/updated".to_string(),
        params: json!({
            "threadId": "thread-1",
            "threadName": "Renamed selected thread"
        }),
    };
    let archived = AppServerPushedFrame {
        id: None,
        method: "thread/archived".to_string(),
        params: json!({
            "threadId": "thread-1"
        }),
    };
    let deleted = AppServerPushedFrame {
        id: None,
        method: "thread/deleted".to_string(),
        params: json!({
            "threadId": "thread-1"
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &status));
    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &rename));
    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &archived
    ));
    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &deleted));

    assert_eq!(snapshot.status.as_deref(), Some("deleted"));
    assert_eq!(snapshot.title.as_deref(), Some("Renamed selected thread"));
}

#[test]
fn live_turn_plan_diff_and_moderation_notifications_reduce_locally() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let plan = AppServerPushedFrame {
        id: None,
        method: "turn/plan/updated".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "explanation": "Current approach",
            "plan": [
                {"step": "Map event", "status": "completed"},
                {"step": "Render update", "status": "inProgress"},
                {"step": "Verify", "status": "pending"}
            ]
        }),
    };
    let diff = AppServerPushedFrame {
        id: None,
        method: "turn/diff/updated".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "diff": "--- a/src/lib.rs\n+++ b/src/lib.rs\n-old\n+new\n"
        }),
    };
    let moderation = AppServerPushedFrame {
        id: None,
        method: "turn/moderationMetadata".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "metadata": {"category": "cyber", "severity": "low"}
        }),
    };

    for frame in [&plan, &diff, &moderation] {
        assert!(live_stream_frame_applies_locally(frame));
        assert!(
            !live_stream_refresh_plan(&AppServerStreamResponse {
                frames: vec![frame.clone()],
                closed: false,
                error: None,
            })
            .refresh_snapshot
        );
        assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, frame));
    }

    assert_eq!(snapshot.turns.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::Plan { id, text }
            if id == "turn-plan:turn-1"
                && text.contains("Current approach")
                && text.contains("[x] Map event")
                && text.contains("[~] Render update")
                && text.contains("[ ] Verify")
    ));
    assert!(matches!(
        &snapshot.turns[0].items[1],
        ThreadItem::Raw { id, label, data }
            if id.as_deref() == Some("turn-diff:turn-1")
                && label == "turn diff"
                && data["diff"].as_str().is_some_and(|diff| diff.contains("+new"))
    ));
    assert!(matches!(
        &snapshot.turns[0].items[2],
        ThreadItem::Raw { id, label, data }
            if id.as_deref() == Some("turn-moderation:turn-1")
                && label == "moderation metadata"
                && data["category"] == "cyber"
    ));
}

#[test]
fn live_server_request_resolved_is_local_noop_cleanup() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let resolved = AppServerPushedFrame {
        id: None,
        method: "serverRequest/resolved".to_string(),
        params: json!({
            "threadId": "thread-1",
            "requestId": 42
        }),
    };

    assert!(live_stream_frame_applies_locally(&resolved));
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![resolved.clone()],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &resolved
    ));
    assert!(snapshot.turns.is_empty());
}

#[test]
fn live_stream_command_output_delta_appends_before_completion() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "item/started".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "item": {
                    "id": "cmd-1",
                    "type": "commandExecution",
                    "command": "printf hello",
                    "status": "running"
                }
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/commandExecution/outputDelta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "cmd-1",
                "delta": "hel"
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/commandExecution/outputDelta".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "cmd-1",
                "delta": "lo\n"
            }),
        },
    ];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert_eq!(snapshot.turns.len(), 1);
    assert_eq!(snapshot.status.as_deref(), Some("active"));
    assert!(snapshot.turns[0].active_started_at_ms.is_some());
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::CommandExecution { id, command, status, output, .. }
            if id == "cmd-1"
                && command == "printf hello"
                && status == "running"
                && output.as_deref() == Some("hello\n")
    ));
}

#[test]
fn live_stream_connection_scoped_command_and_process_notifications_reduce_locally() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "command/exec/outputDelta".to_string(),
            params: json!({
                "processId": "shell-1",
                "stream": "stdout",
                "deltaBase64": "aGVs",
                "capReached": false
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "command/exec/outputDelta".to_string(),
            params: json!({
                "processId": "shell-1",
                "stream": "stdout",
                "deltaBase64": "bG8K",
                "capReached": true
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "process/outputDelta".to_string(),
            params: json!({
                "processHandle": "proc-1",
                "stream": "stdout",
                "deltaBase64": "cnVuCg==",
                "capReached": false
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "process/exited".to_string(),
            params: json!({
                "processHandle": "proc-1",
                "exitCode": 1,
                "stdout": "",
                "stdoutCapReached": false,
                "stderr": "fail\n",
                "stderrCapReached": true
            }),
        },
    ];

    for frame in &frames {
        assert!(live_stream_frame_applies_locally(frame));
        assert!(
            !live_stream_refresh_plan(&AppServerStreamResponse {
                frames: vec![frame.clone()],
                closed: false,
                error: None,
            })
            .refresh_snapshot
        );
    }
    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert_eq!(snapshot.turns.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::CommandExecution { id, status, output, .. }
            if id == "command-exec:shell-1"
                && status == "running"
                && output.as_deref() == Some("hello\n[stdout output truncated]\n")
    ));
    assert!(matches!(
        &snapshot.turns[0].items[1],
        ThreadItem::CommandExecution { id, status, output, exit_code, .. }
            if id == "process:proc-1"
                && status == "failed"
                && *exit_code == Some(1)
                && output.as_deref() == Some("run\nfail\n[stderr output truncated]\n")
    ));
}

#[test]
fn live_stream_remaining_protocol_notifications_reduce_locally_without_refresh() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "thread/goal/updated".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "goal": {"objective": "finish parity", "status": "inProgress"}
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "thread/goal/cleared".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1"
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "thread/settings/updated".to_string(),
            params: json!({
                "threadId": "thread-1",
                "settings": {"model": "gpt-5.4-mini", "effort": "low"}
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "thread/tokenUsage/updated".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "tokenUsage": {"inputTokens": 10, "outputTokens": 3}
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "hook/started".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "run": {"id": "hook-1", "name": "pre-command"}
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "hook/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "run": {"id": "hook-1", "name": "pre-command", "status": "completed"}
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/autoApprovalReview/started".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "reviewId": "review-1",
                "action": {"type": "command", "command": "cargo test"},
                "review": {"decision": "allow"}
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "item/autoApprovalReview/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "reviewId": "review-1",
                "decisionSource": "auto",
                "completedAtMs": 123
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "rawResponseItem/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "item": {
                    "id": "raw-agent",
                    "type": "agentMessage",
                    "text": "raw completed"
                }
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "fuzzyFileSearch/sessionUpdated".to_string(),
            params: json!({
                "sessionId": "search-1",
                "query": "main",
                "files": [{"path": "src/main.rs"}]
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "fuzzyFileSearch/sessionCompleted".to_string(),
            params: json!({
                "sessionId": "search-1"
            }),
        },
    ];

    for frame in &frames {
        assert!(live_stream_frame_applies_locally(frame), "{}", frame.method);
        assert!(
            !live_stream_refresh_plan(&AppServerStreamResponse {
                frames: vec![frame.clone()],
                closed: false,
                error: None,
            })
            .refresh_snapshot,
            "{}",
            frame.method
        );
    }
    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    let turn = snapshot
        .turns
        .iter()
        .find(|turn| turn.turn_id.as_deref() == Some("turn-1"))
        .expect("turn-scoped notifications reduce into turn");
    assert!(turn.active_started_at_ms.is_some());
    assert!(matches!(
        turn.items
            .iter()
            .find(|item| matches!(item, ThreadItem::Raw { label, .. } if label == "thread goal")),
        Some(ThreadItem::Raw { data, .. }) if data["goal"]["objective"] == "finish parity"
    ));
    assert!(matches!(
        turn.items.iter().find(
            |item| matches!(item, ThreadItem::Raw { label, .. } if label == "thread settings")
        ),
        Some(ThreadItem::Raw { data, .. }) if data["settings"]["model"] == "gpt-5.4-mini"
    ));
    assert!(matches!(
        turn.items.iter().find(
            |item| matches!(item, ThreadItem::Raw { label, .. } if label == "thread token usage")
        ),
        Some(ThreadItem::Raw { data, .. }) if data["tokenUsage"]["outputTokens"] == 3
    ));
    assert!(matches!(
        turn.items.iter().find(|item| matches!(item, ThreadItem::Raw { id, label, .. } if id.as_deref() == Some("hook:hook-1") && label == "hook")),
        Some(ThreadItem::Raw { data, .. }) if data["status"] == "completed"
    ));
    assert!(matches!(
        turn.items.iter().find(|item| matches!(item, ThreadItem::Raw { id, label, .. } if id.as_deref() == Some("auto-approval-review:review-1") && label == "auto approval review")),
        Some(ThreadItem::Raw { data, .. }) if data["status"] == "completed"
    ));
    assert!(matches!(
        turn.items
            .iter()
            .find(|item| matches!(item, ThreadItem::AgentMessage { id, .. } if id == "raw-agent")),
        Some(ThreadItem::AgentMessage { text, .. }) if text == "raw completed"
    ));
    assert!(matches!(
        turn.items.iter().find(|item| matches!(item, ThreadItem::Raw { id, label, .. } if id.as_deref() == Some("fuzzy-file-search:search-1") && label == "fuzzy file search")),
        Some(ThreadItem::Raw { data, .. }) if data["status"] == "completed"
    ));
}

#[test]
fn live_stream_plan_delta_appends_before_completion() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let first = AppServerPushedFrame {
        id: None,
        method: "item/plan/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "plan-1",
            "delta": "- read "
        }),
    };
    let second = AppServerPushedFrame {
        id: None,
        method: "item/plan/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "plan-1",
            "delta": "files\n"
        }),
    };

    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![first.clone()],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &first));
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::Plan { id, text } if id == "plan-1" && text == "- read "
    ));

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &second));
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::Plan { id, text } if id == "plan-1" && text == "- read files\n"
    ));
}

#[test]
fn live_stream_reasoning_deltas_append_by_index() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let summary_first = AppServerPushedFrame {
        id: None,
        method: "item/reasoning/summaryTextDelta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "reasoning-1",
            "summaryIndex": 0,
            "delta": "checking "
        }),
    };
    let summary_first_tail = AppServerPushedFrame {
        id: None,
        method: "item/reasoning/summaryTextDelta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "reasoning-1",
            "summaryIndex": 0,
            "delta": "state"
        }),
    };
    let summary_second = AppServerPushedFrame {
        id: None,
        method: "item/reasoning/summaryPartAdded".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "reasoning-1",
            "summaryIndex": 1
        }),
    };
    let summary_second_delta = AppServerPushedFrame {
        id: None,
        method: "item/reasoning/summaryTextDelta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "reasoning-1",
            "summaryIndex": 1,
            "delta": "reading file"
        }),
    };
    let content = AppServerPushedFrame {
        id: None,
        method: "item/reasoning/textDelta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "reasoning-1",
            "contentIndex": 0,
            "delta": "raw thought"
        }),
    };

    for frame in [
        summary_first,
        summary_first_tail,
        summary_second,
        summary_second_delta,
        content,
    ] {
        assert!(live_stream_frame_applies_locally(&frame));
        assert!(
            !live_stream_refresh_plan(&AppServerStreamResponse {
                frames: vec![frame.clone()],
                closed: false,
                error: None,
            })
            .refresh_snapshot
        );
        assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &frame));
    }

    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::Reasoning { id, summary, content }
            if id == "reasoning-1"
                && summary == &vec!["checking state".to_string(), "reading file".to_string()]
                && content == &vec!["raw thought".to_string()]
    ));
}

#[test]
fn live_stream_terminal_interaction_updates_command_cell_without_refresh() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let wait = AppServerPushedFrame {
        id: None,
        method: "item/commandExecution/terminalInteraction".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "cmd-1",
            "stdin": ""
        }),
    };
    let input = AppServerPushedFrame {
        id: None,
        method: "item/commandExecution/terminalInteraction".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "cmd-1",
            "stdin": "y"
        }),
    };

    for frame in [wait, input] {
        assert!(live_stream_frame_applies_locally(&frame));
        assert!(
            !live_stream_refresh_plan(&AppServerStreamResponse {
                frames: vec![frame.clone()],
                closed: false,
                error: None,
            })
            .refresh_snapshot
        );
        assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &frame));
    }

    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::CommandExecution { id, status, output, .. }
            if id == "cmd-1"
                && status == "running"
                && output.as_deref() == Some(
                    "[Waited for background terminal]\n[Interacted with background terminal]\ny\n"
                )
    ));
}

#[test]
fn live_stream_file_change_patch_updated_uses_v2_changes_without_refresh() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frame = AppServerPushedFrame {
        id: None,
        method: "item/fileChange/patchUpdated".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "patch-1",
            "changes": [
                {
                    "path": "/repo/src/lib.rs",
                    "kind": {"type": "update"},
                    "diff": "--- a/src/lib.rs\n+++ b/src/lib.rs\n-old\n+new\n"
                }
            ]
        }),
    };

    assert!(live_stream_frame_applies_locally(&frame));
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![frame.clone()],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &frame));

    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::FileChange { id, status, entries }
            if id == "patch-1"
                && status == "Edited 1 file"
                && entries.len() == 1
                && entries[0].path == "/repo/src/lib.rs"
                && entries[0].change_type == "update"
                && entries[0].additions == 1
                && entries[0].deletions == 1
                && entries[0].diff.as_deref() == Some("--- a/src/lib.rs\n+++ b/src/lib.rs\n-old\n+new\n")
    ));
}

#[test]
fn live_stream_legacy_file_change_output_delta_accumulates_visible_raw_item() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let first = AppServerPushedFrame {
        id: None,
        method: "item/fileChange/outputDelta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "patch-legacy",
            "delta": "Applying "
        }),
    };
    let second = AppServerPushedFrame {
        id: None,
        method: "item/fileChange/outputDelta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "patch-legacy",
            "delta": "patch\n"
        }),
    };

    for frame in [&first, &second] {
        assert!(live_stream_frame_applies_locally(frame));
        assert!(
            !live_stream_refresh_plan(&AppServerStreamResponse {
                frames: vec![frame.clone()],
                closed: false,
                error: None,
            })
            .refresh_snapshot
        );
        assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, frame));
    }

    assert_eq!(snapshot.turns[0].items.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::Raw { id, label, data }
            if id.as_deref() == Some("file-change-output:patch-legacy")
                && label == "file change output"
                && data["output"] == "Applying patch\n"
    ));
}

#[test]
fn live_stream_file_change_started_and_completed_update_same_item() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let started = AppServerPushedFrame {
        id: None,
        method: "item/started".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "patch-1",
                "type": "fileChange",
                "changes": [
                    {
                        "path": "/repo/src/lib.rs",
                        "kind": {"type": "update"},
                        "diff": "--- a/src/lib.rs\n+++ b/src/lib.rs\n-old\n+new\n"
                    }
                ]
            }
        }),
    };
    let completed = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "patch-1",
                "type": "fileChange",
                "changes": [
                    {
                        "path": "/repo/src/lib.rs",
                        "kind": {"type": "update"},
                        "diff": "--- a/src/lib.rs\n+++ b/src/lib.rs\n-old\n+new\n+tail\n"
                    }
                ]
            }
        }),
    };

    assert!(live_stream_frame_applies_locally(&started));
    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &started));
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::FileChange { id, status, entries }
            if id == "patch-1"
                && status == "Edited 1 file"
                && entries.len() == 1
                && entries[0].additions == 1
                && entries[0].deletions == 1
    ));

    assert!(live_stream_frame_applies_locally(&completed));
    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &completed
    ));
    assert_eq!(snapshot.turns[0].items.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::FileChange { id, status, entries }
            if id == "patch-1"
                && status == "Edited 1 file"
                && entries.len() == 1
                && entries[0].additions == 2
                && entries[0].deletions == 1
    ));
}

#[test]
fn live_stream_mcp_progress_is_visible_until_completion_preserves_result_fields() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let started = AppServerPushedFrame {
        id: None,
        method: "item/started".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "mcp-1",
                "type": "mcpToolCall",
                "server": "docs",
                "tool": "lookup",
                "status": "inProgress",
                "arguments": {"query": "codex"}
            }
        }),
    };
    let progress = AppServerPushedFrame {
        id: None,
        method: "item/mcpToolCall/progress".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "mcp-1",
            "message": "Reading index"
        }),
    };
    let completed = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "id": "mcp-1",
                "type": "mcpToolCall",
                "server": "docs",
                "tool": "lookup",
                "status": "completed",
                "arguments": {"query": "codex"},
                "result": {"content": [{"type": "text", "text": "found"}]},
                "durationMs": 42
            }
        }),
    };

    for frame in [&started, &progress, &completed] {
        assert!(live_stream_frame_applies_locally(frame));
        assert!(
            !live_stream_refresh_plan(&AppServerStreamResponse {
                frames: vec![frame.clone()],
                closed: false,
                error: None,
            })
            .refresh_snapshot
        );
        assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, frame));
    }

    assert_eq!(snapshot.turns[0].items.len(), 2);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::McpToolCall { id, server, tool, status, result, duration_ms, .. }
            if id == "mcp-1"
                && server == "docs"
                && tool == "lookup"
                && status == "completed"
                && result.as_ref().is_some_and(|result| result["content"][0]["text"] == "found")
                && *duration_ms == Some(42)
    ));
    assert!(matches!(
        &snapshot.turns[0].items[1],
        ThreadItem::Raw { id, label, data }
            if id.as_deref() == Some("mcp-progress:mcp-1")
                && label == "mcp progress"
                && data["message"] == "Reading index"
    ));
}

#[test]
fn live_stream_lifecycle_model_and_deprecation_notifications_reduce_locally() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "thread/compacted".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1"
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "model/rerouted".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "fromModel": "gpt-5",
                "toModel": "gpt-5-mini",
                "reason": "highRiskCyberActivity"
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "model/safetyBuffering/updated".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "model": "gpt-5",
                "useCases": ["cyber"],
                "reasons": ["verification"],
                "showBufferingUi": true,
                "fasterModel": "gpt-5-mini"
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "deprecationNotice".to_string(),
            params: json!({
                "summary": "thread/compacted is deprecated",
                "details": "Use contextCompaction items."
            }),
        },
    ];

    for frame in &frames {
        assert!(live_stream_frame_applies_locally(frame));
        assert!(
            !live_stream_refresh_plan(&AppServerStreamResponse {
                frames: vec![frame.clone()],
                closed: false,
                error: None,
            })
            .refresh_snapshot
        );
    }
    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));

    assert_eq!(snapshot.turns.len(), 1);
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::ContextCompaction { id } if id == "context-compaction:turn-1"
    ));
    assert!(matches!(
        &snapshot.turns[0].items[1],
        ThreadItem::LifecycleNotice { id, text }
            if id == "model-rerouted:turn-1"
                && text == "Model rerouted from gpt-5 to gpt-5-mini"
    ));
    assert!(matches!(
        &snapshot.turns[0].items[2],
        ThreadItem::Raw { id, label, data }
            if id.as_deref() == Some("model-safety-buffering:turn-1")
                && label == "model safety buffering"
                && data["message"] == "Safety buffering active for gpt-5; faster model available: gpt-5-mini"
    ));
    assert!(matches!(
        &snapshot.turns[0].items[3],
        ThreadItem::Raw { id, label, data }
            if id.as_deref() == Some("deprecation-notice:thread/compacted is deprecated")
                && label == "deprecation notice"
                && data["message"] == "thread/compacted is deprecated"
                && data["details"] == "Use contextCompaction items."
    ));
}

#[test]
fn non_reduced_progress_frames_do_not_request_snapshot_refresh() {
    let delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "agent-1",
            "delta": "partial"
        }),
    };
    let reasoning = AppServerPushedFrame {
        id: None,
        method: "item/reasoning/textDelta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "reasoning-1",
            "delta": "thinking"
        }),
    };
    let item_updated = AppServerPushedFrame {
        id: None,
        method: "item/updated".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "agent-1"
        }),
    };

    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![delta.clone(), reasoning.clone(), item_updated],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![reasoning],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
    assert!(
        !live_stream_refresh_plan(&AppServerStreamResponse {
            frames: vec![delta],
            closed: false,
            error: None,
        })
        .refresh_snapshot
    );
}

#[test]
fn live_stream_locality_predicate_matches_snapshot_reducer() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let delta = AppServerPushedFrame {
        id: None,
        method: "item/agentMessage/delta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "agent-1",
            "delta": "chunk"
        }),
    };

    assert!(live_stream_frame_applies_locally(&delta));
    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &delta));
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::AgentMessage { text, .. } if text == "chunk"
    ));

    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: Vec::new(),
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let reasoning_delta = AppServerPushedFrame {
        id: None,
        method: "item/reasoning/textDelta".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "reasoning-1",
            "delta": "thinking"
        }),
    };
    let malformed_completion = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {"id": "agent-1"}
        }),
    };

    assert!(live_stream_frame_applies_locally(&reasoning_delta));
    assert!(apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &reasoning_delta
    ));
    assert!(matches!(
        &snapshot.turns[0].items[0],
        ThreadItem::Reasoning { id, content, .. }
            if id == "reasoning-1" && content == &vec!["thinking".to_string()]
    ));
    assert!(!live_stream_frame_applies_locally(&malformed_completion));
    assert!(!apply_live_stream_frame_to_snapshot(
        &mut snapshot,
        &malformed_completion
    ));
}

#[test]
fn live_stream_steering_user_message_places_in_active_turn_with_restore_id() {
    // After a steer, the app-server rewinds the conversation to the restore
    // point and appends a steeringUserMessage item. The live stream must place
    // it as a SteeringUserMessage ThreadItem with the correct restore id, not
    // leak it into agent message text or drop it.
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("original".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "partial".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "rawResponseItem/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "type": "steeringUserMessage",
                "id": "steer-1",
                "restoreMessage": {"id": "restore-1"},
                "input": [{"type": "text", "text": "change course"}]
            }
        }),
    }];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));
    assert!(snapshot.turns[0].items.iter().any(|item| matches!(
        item,
        ThreadItem::SteeringUserMessage {
            id,
            restore_message_id,
            content,
        } if id == "steer-1"
            && restore_message_id == "restore-1"
            && !content.is_empty()
    )));
}

#[test]
fn live_stream_user_message_after_agent_stays_visible_as_followup_item() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("generate long poem".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "partial".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let frame = AppServerPushedFrame {
        id: None,
        method: "item/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "type": "userMessage",
                "id": "item-58",
                "clientId": "ui-1783487035849",
                "content": [{"type": "text", "text": "stop"}]
            }
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(&mut snapshot, &frame));
    assert_eq!(
        snapshot.turns[0].user_message.as_deref(),
        Some("generate long poem")
    );
    assert!(snapshot.turns[0].items.iter().any(|item| matches!(
        item,
        ThreadItem::UserMessage { id, content, .. }
            if id == "item-58"
                && content.iter().any(|input| matches!(
                    input,
                    UserInput::Text { text, .. } if text == "stop"
                ))
    )));
}

#[test]
fn live_stream_steering_user_message_survives_turn_completed_before_item_completion() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("original".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "partial".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "turn/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "turn": {"id": "turn-1", "status": "completed"}
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "rawResponseItem/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "item": {
                    "type": "steeringUserMessage",
                    "id": "steer-1",
                    "restoreMessage": {"id": "restore-1"},
                    "input": [{"type": "text", "text": "change course"}]
                }
            }),
        },
    ];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));
    assert!(snapshot.turns[0].items.iter().any(|item| matches!(
        item,
        ThreadItem::SteeringUserMessage {
            id,
            restore_message_id,
            content,
        } if id == "steer-1"
            && restore_message_id == "restore-1"
            && !content.is_empty()
    )));
}

#[test]
fn live_stream_steered_item_is_preserved_on_refresh() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("original".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "partial".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "rawResponseItem/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "type": "steered",
                "id": "steered-1"
            }
        }),
    }];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));
    assert!(snapshot.turns[0].items.iter().any(|item| matches!(
        item,
        ThreadItem::Steered { id } if id == "steered-1"
    )));
}

#[test]
fn live_stream_steered_item_survives_turn_completed_before_item_completion() {
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("original".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "partial".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let frames = vec![
        AppServerPushedFrame {
            id: None,
            method: "turn/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "turn": {"id": "turn-1", "status": "completed"}
            }),
        },
        AppServerPushedFrame {
            id: None,
            method: "rawResponseItem/completed".to_string(),
            params: json!({
                "threadId": "thread-1",
                "turnId": "turn-1",
                "item": {
                    "type": "steered",
                    "id": "steered-1"
                }
            }),
        },
    ];

    assert!(apply_live_stream_frames_to_snapshot(&mut snapshot, &frames));
    assert!(snapshot.turns[0].items.iter().any(|item| matches!(
        item,
        ThreadItem::Steered { id } if id == "steered-1"
    )));
}

#[test]
fn steer_response_is_synthesized_into_live_snapshot_when_server_pushes_no_bubble() {
    let mut live_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![
            Turn {
                user_message: Some("original".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "partial".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-1".to_string()),
                status: None,
                work_duration_ms: None,
                active_started_at_ms: Some(1),
            },
            Turn {
                user_message: Some("later".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-2".to_string(),
                    text: "partial".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-2".to_string()),
                status: None,
                work_duration_ms: None,
                active_started_at_ms: Some(2),
            },
        ],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let request = TurnSteerRequest {
        thread_id: "thread-1".to_string(),
        expected_turn_id: "turn-2".to_string(),
        prompt: "change course".to_string(),
        attachments: Vec::new(),
        client_user_message_id: None,
    };
    let response = TurnSteerResponse {
        turn_id: Some("turn-2".to_string()),
        pushed_frames: Vec::new(),
        error: None,
    };

    assert!(apply_steer_response_to_live_snapshot(
        &mut live_snapshot,
        &request,
        &response
    ));

    assert!(matches!(
        &live_snapshot.turns[1].items[1],
        ThreadItem::SteeringUserMessage {
            id,
            restore_message_id,
            content,
        } if id == "turn-2"
            && restore_message_id == "turn-2"
            && content.iter().any(|item| matches!(
                item,
                UserInput::Text { text, .. } if text == "change course"
            ))
    ));
}

#[test]
fn live_stream_real_steering_message_replaces_synthetic_steer_bubble() {
    let mut live_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("generate a long poem".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "partial response".to_string(),
                phase: None,
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let request = TurnSteerRequest {
        thread_id: "thread-1".to_string(),
        expected_turn_id: "turn-1".to_string(),
        prompt: "stop".to_string(),
        attachments: Vec::new(),
        client_user_message_id: None,
    };
    let response = TurnSteerResponse {
        turn_id: None,
        pushed_frames: Vec::new(),
        error: None,
    };

    assert!(apply_steer_response_to_live_snapshot(
        &mut live_snapshot,
        &request,
        &response
    ));
    assert_eq!(
        live_snapshot.turns[0]
            .items
            .iter()
            .filter(|item| matches!(item, ThreadItem::SteeringUserMessage { .. }))
            .count(),
        1
    );

    let real_steer_frame = AppServerPushedFrame {
        id: None,
        method: "rawResponseItem/completed".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "item": {
                "type": "steeringUserMessage",
                "id": "steer-real-1",
                "restoreMessage": {"id": "turn-1"},
                "input": [{"type": "text", "text": "stop"}]
            }
        }),
    };

    assert!(apply_live_stream_frame_to_snapshot(
        &mut live_snapshot,
        &real_steer_frame
    ));

    let steering_items = live_snapshot.turns[0]
        .items
        .iter()
        .filter_map(|item| match item {
            ThreadItem::SteeringUserMessage {
                id,
                restore_message_id,
                content,
            } => Some((id, restore_message_id, content)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(steering_items.len(), 1);
    assert_eq!(steering_items[0].0, "steer-real-1");
    assert_eq!(steering_items[0].1, "turn-1");
    assert!(steering_items[0].2.iter().any(|input| matches!(
        input,
        UserInput::Text { text, .. } if text == "stop"
    )));
}

#[test]
fn steer_then_refresh_preserves_partial_response_on_later_turn() {
    let mut previous_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![
            Turn {
                user_message: Some("first".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "first answer".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-1".to_string()),
                status: Some("completed".to_string()),
                work_duration_ms: Some(1000),
                active_started_at_ms: None,
            },
            Turn {
                user_message: Some("second".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "live-agent".to_string(),
                    text: "already visible\nbefore steer\nmust remain".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-2".to_string()),
                status: Some("running".to_string()),
                work_duration_ms: None,
                active_started_at_ms: Some(2),
            },
        ],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let request = TurnSteerRequest {
        thread_id: "thread-1".to_string(),
        expected_turn_id: "turn-2".to_string(),
        prompt: "change course".to_string(),
        attachments: Vec::new(),
        client_user_message_id: None,
    };
    let response = TurnSteerResponse {
        turn_id: Some("turn-2".to_string()),
        pushed_frames: Vec::new(),
        error: None,
    };

    assert!(apply_steer_response_to_live_snapshot(
        &mut previous_snapshot,
        &request,
        &response
    ));

    let refreshed_snapshot = live_thread_snapshot_from_response(
        "thread-1",
        AppServerThreadResponse {
            title: Some("Thread".to_string()),
            turns: vec![
                Turn {
                    user_message: Some("first".to_string()),
                    user_inputs: Vec::new(),
                    items: vec![ThreadItem::AgentMessage {
                        id: "agent-1".to_string(),
                        text: "first answer".to_string(),
                        phase: None,
                    }],
                    turn_id: Some("turn-1".to_string()),
                    status: Some("completed".to_string()),
                    work_duration_ms: Some(1000),
                    active_started_at_ms: None,
                },
                Turn {
                    user_message: Some("second".to_string()),
                    user_inputs: Vec::new(),
                    items: Vec::new(),
                    turn_id: Some("turn-2".to_string()),
                    status: Some("completed".to_string()),
                    work_duration_ms: Some(1000),
                    active_started_at_ms: None,
                },
            ],
            error: None,
            status: Some("idle".to_string()),
            cwd: Some("/repo".to_string()),
        },
        Some(&previous_snapshot),
    );

    assert!(refreshed_snapshot.turns[1]
        .items
        .iter()
        .any(|item| matches!(
            item,
            ThreadItem::AgentMessage { id, text, .. }
                if id == "live-agent" && text == "already visible\nbefore steer\nmust remain"
        )));
    assert!(refreshed_snapshot.turns[1]
        .items
        .iter()
        .any(|item| matches!(
            item,
            ThreadItem::SteeringUserMessage { content, .. }
                if content.iter().any(|input| matches!(
                    input,
                    UserInput::Text { text, .. } if text == "change course"
                ))
        )));
}

#[test]
fn steer_refresh_preserves_visible_partial_agent_response() {
    let previous_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("original".to_string()),
            user_inputs: Vec::new(),
            items: vec![
                ThreadItem::AgentMessage {
                    id: "old-agent".to_string(),
                    text: "old answer".to_string(),
                    phase: None,
                },
                ThreadItem::AgentMessage {
                    id: "live-agent".to_string(),
                    text: "line 1\nline 2\nline 3".to_string(),
                    phase: None,
                },
                ThreadItem::SteeringUserMessage {
                    id: "turn-1".to_string(),
                    restore_message_id: "turn-1".to_string(),
                    content: vec![UserInput::Text {
                        text: "change course".to_string(),
                        text_elements: Vec::new(),
                    }],
                },
            ],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let restored_snapshot = live_thread_snapshot_from_response(
        "thread-1",
        AppServerThreadResponse {
            title: Some("Thread".to_string()),
            turns: vec![Turn {
                user_message: Some("original".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "old-agent".to_string(),
                    text: "old answer".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-1".to_string()),
                status: None,
                work_duration_ms: None,
                active_started_at_ms: Some(1),
            }],
            error: None,
            status: Some("active".to_string()),
            cwd: Some("/repo".to_string()),
        },
        Some(&previous_snapshot),
    );
    assert!(restored_snapshot.turns[0].items.iter().any(|item| matches!(
        item,
        ThreadItem::SteeringUserMessage { content, .. }
            if content.iter().any(|input| matches!(
                input,
                UserInput::Text { text, .. } if text == "change course"
            ))
    )));
    assert!(restored_snapshot.turns[0].items.iter().any(|item| matches!(
        item,
        ThreadItem::AgentMessage { id, text, .. }
            if id == "live-agent" && text == "line 1\nline 2\nline 3"
    )));
}

#[test]
fn completed_steer_refresh_does_not_preserve_stale_partial_agent_response() {
    let previous_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("original".to_string()),
            user_inputs: Vec::new(),
            items: vec![
                ThreadItem::AgentMessage {
                    id: "old-agent".to_string(),
                    text: "old answer".to_string(),
                    phase: None,
                },
                ThreadItem::AgentMessage {
                    id: "live-agent".to_string(),
                    text: "stale partial".to_string(),
                    phase: None,
                },
                ThreadItem::SteeringUserMessage {
                    id: "turn-1".to_string(),
                    restore_message_id: "turn-1".to_string(),
                    content: vec![UserInput::Text {
                        text: "change course".to_string(),
                        text_elements: Vec::new(),
                    }],
                },
            ],
            turn_id: Some("turn-1".to_string()),
            status: Some("completed".to_string()),
            work_duration_ms: None,
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };

    let restored_snapshot = live_thread_snapshot_from_response(
        "thread-1",
        AppServerThreadResponse {
            title: Some("Thread".to_string()),
            turns: vec![Turn {
                user_message: Some("original".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "old-agent".to_string(),
                    text: "final answer".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-1".to_string()),
                status: Some("completed".to_string()),
                work_duration_ms: Some(1000),
                active_started_at_ms: None,
            }],
            error: None,
            status: Some("idle".to_string()),
            cwd: Some("/repo".to_string()),
        },
        Some(&previous_snapshot),
    );

    assert!(restored_snapshot.turns[0].items.iter().all(|item| {
        !matches!(
            item,
            ThreadItem::AgentMessage { id, .. } if id == "live-agent"
        )
    }));
}

#[test]
fn refresh_preserves_steering_items_by_restore_message_id() {
    let previous_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("restored".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::SteeringUserMessage {
                id: "steer-1".to_string(),
                restore_message_id: "restore-1".to_string(),
                content: Vec::new(),
            }],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let mut fresh_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("restored".to_string()),
            user_inputs: Vec::new(),
            items: vec![ThreadItem::AgentMessage {
                id: "agent-1".to_string(),
                text: "done".to_string(),
                phase: None,
            }],
            turn_id: Some("restore-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };

    crate::preserve_steering_items_from_previous_snapshot(&mut fresh_snapshot, &previous_snapshot);
    assert!(fresh_snapshot.turns[0].items.iter().any(|item| matches!(
        item,
        ThreadItem::SteeringUserMessage {
            restore_message_id,
            ..
        } if restore_message_id == "restore-1"
    )));
}

#[test]
fn refresh_does_not_duplicate_synthetic_steer_when_snapshot_has_matching_user_message() {
    let steer_content = vec![UserInput::Text {
        text: "stop".to_string(),
        text_elements: Vec::new(),
    }];
    let previous_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("generate long poem".to_string()),
            user_inputs: Vec::new(),
            items: vec![
                ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "partial".to_string(),
                    phase: None,
                },
                ThreadItem::SteeringUserMessage {
                    id: "turn-1".to_string(),
                    restore_message_id: "turn-1".to_string(),
                    content: steer_content.clone(),
                },
            ],
            turn_id: Some("turn-1".to_string()),
            status: Some("running".to_string()),
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let mut fresh_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: None,
            user_inputs: Vec::new(),
            items: vec![
                ThreadItem::UserMessage {
                    id: "item-56".to_string(),
                    client_id: None,
                    content: vec![UserInput::Text {
                        text: "generate long poem".to_string(),
                        text_elements: Vec::new(),
                    }],
                },
                ThreadItem::AgentMessage {
                    id: "item-57".to_string(),
                    text: "done".to_string(),
                    phase: Some("final_answer".to_string()),
                },
                ThreadItem::UserMessage {
                    id: "item-58".to_string(),
                    client_id: Some("ui-1783487035849".to_string()),
                    content: steer_content,
                },
                ThreadItem::AgentMessage {
                    id: "item-60".to_string(),
                    text: "Stopped.".to_string(),
                    phase: Some("final_answer".to_string()),
                },
            ],
            turn_id: Some("turn-1".to_string()),
            status: Some("completed".to_string()),
            work_duration_ms: Some(29_991),
            active_started_at_ms: None,
        }],
        error: None,
        status: Some("idle".to_string()),
        cwd: Some("/repo".to_string()),
    };

    crate::preserve_steering_items_from_previous_snapshot(&mut fresh_snapshot, &previous_snapshot);

    assert_eq!(
        fresh_snapshot.turns[0]
            .items
            .iter()
            .filter(|item| matches!(item, ThreadItem::SteeringUserMessage { .. }))
            .count(),
        0
    );
    assert_eq!(
        fresh_snapshot.turns[0]
            .items
            .iter()
            .filter(|item| matches!(
                item,
                ThreadItem::UserMessage { content, .. } if content == &vec![UserInput::Text {
                    text: "stop".to_string(),
                    text_elements: Vec::new(),
                }]
            ))
            .count(),
        1
    );
}

#[test]
fn refresh_preserves_steering_message_when_fresh_snapshot_has_steered_marker() {
    let previous_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("restored".to_string()),
            user_inputs: Vec::new(),
            items: vec![
                ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "partial".to_string(),
                    phase: None,
                },
                ThreadItem::SteeringUserMessage {
                    id: "steer-1".to_string(),
                    restore_message_id: "restore-1".to_string(),
                    content: vec![UserInput::Text {
                        text: "change course".to_string(),
                        text_elements: Vec::new(),
                    }],
                },
                ThreadItem::Steered {
                    id: "steered-1".to_string(),
                },
            ],
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let mut fresh_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![Turn {
            user_message: Some("restored".to_string()),
            user_inputs: Vec::new(),
            items: vec![
                ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "done".to_string(),
                    phase: None,
                },
                ThreadItem::Steered {
                    id: "steered-1".to_string(),
                },
            ],
            turn_id: Some("restore-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };

    crate::preserve_steering_items_from_previous_snapshot(&mut fresh_snapshot, &previous_snapshot);

    assert!(fresh_snapshot.turns[0].items.iter().any(|item| matches!(
        item,
        ThreadItem::SteeringUserMessage {
            id,
            restore_message_id,
            content,
        } if id == "steer-1"
            && restore_message_id == "restore-1"
            && content.iter().any(|input| matches!(
                input,
                UserInput::Text { text, .. } if text == "change course"
            ))
    )));
    assert_eq!(
        fresh_snapshot.turns[0]
            .items
            .iter()
            .filter(|item| matches!(item, ThreadItem::Steered { .. }))
            .count(),
        1
    );
}

#[test]
fn refresh_preserves_all_steering_items_across_multiple_turns() {
    let previous_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![
            Turn {
                user_message: Some("first".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::SteeringUserMessage {
                    id: "steer-1".to_string(),
                    restore_message_id: "restore-1".to_string(),
                    content: vec![UserInput::Text {
                        text: "first steer".to_string(),
                        text_elements: Vec::new(),
                    }],
                }],
                turn_id: Some("turn-1".to_string()),
                status: None,
                work_duration_ms: None,
                active_started_at_ms: Some(1),
            },
            Turn {
                user_message: Some("second".to_string()),
                user_inputs: Vec::new(),
                items: vec![
                    ThreadItem::AgentMessage {
                        id: "agent-2".to_string(),
                        text: "partial".to_string(),
                        phase: None,
                    },
                    ThreadItem::Steered {
                        id: "steered-2".to_string(),
                    },
                ],
                turn_id: Some("turn-2".to_string()),
                status: None,
                work_duration_ms: None,
                active_started_at_ms: Some(2),
            },
        ],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };
    let mut fresh_snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: Some("Thread".to_string()),
        turns: vec![
            Turn {
                user_message: Some("first".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-1".to_string(),
                    text: "done".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-1".to_string()),
                status: None,
                work_duration_ms: None,
                active_started_at_ms: Some(1),
            },
            Turn {
                user_message: Some("second".to_string()),
                user_inputs: Vec::new(),
                items: vec![ThreadItem::AgentMessage {
                    id: "agent-2".to_string(),
                    text: "done".to_string(),
                    phase: None,
                }],
                turn_id: Some("turn-2".to_string()),
                status: None,
                work_duration_ms: None,
                active_started_at_ms: Some(2),
            },
        ],
        error: None,
        status: Some("active".to_string()),
        cwd: Some("/repo".to_string()),
    };

    crate::preserve_steering_items_from_previous_snapshot(&mut fresh_snapshot, &previous_snapshot);

    assert!(fresh_snapshot.turns[0].items.iter().any(|item| matches!(
        item,
        ThreadItem::SteeringUserMessage {
            id,
            restore_message_id,
            ..
        } if id == "steer-1" && restore_message_id == "restore-1"
    )));
    assert!(fresh_snapshot.turns[1].items.iter().any(|item| matches!(
        item,
        ThreadItem::Steered { id } if id == "steered-2"
    )));
}

#[test]
fn live_stream_empty_pushed_frames_do_not_change_snapshot() {
    // Steer returns turn_id with empty pushed_frames. Applying empty frames
    // must be a no-op, which is why the steer success path refreshes the
    // snapshot from the server instead of relying on pushed_frames.
    let original_items_len = 3;
    let mut snapshot = LiveThreadSnapshot {
        thread_id: "thread-1".to_string(),
        title: None,
        turns: vec![Turn {
            user_message: Some("hello".to_string()),
            user_inputs: Vec::new(),
            items: (0..original_items_len)
                .map(|n| ThreadItem::AgentMessage {
                    id: format!("agent-{n}"),
                    text: format!("item {n}"),
                    phase: None,
                })
                .collect(),
            turn_id: Some("turn-1".to_string()),
            status: None,
            work_duration_ms: None,
            active_started_at_ms: Some(1),
        }],
        error: None,
        status: Some("active".to_string()),
        cwd: None,
    };

    let empty_frames: Vec<AppServerPushedFrame> = Vec::new();
    assert!(!apply_live_stream_frames_to_snapshot(
        &mut snapshot,
        &empty_frames
    ));
    assert_eq!(snapshot.turns[0].items.len(), original_items_len);
}
