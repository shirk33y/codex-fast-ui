use super::{
    append_local_lifecycle_notices, choose_default_model, choose_selected_thread_id,
    default_effort_if_empty, filter_conversations_for_search, live_refresh_should_continue,
    optional_string, protected_thread_is_listed, restart_thread_resource,
    should_apply_initial_url_thread_id, should_auto_select_thread, stream_frames_end_turn,
    stream_frames_imply_refresh, thread_id_for_submit, thread_id_from_search,
    thread_resource_matches, top_app_notice, LocalLifecycleNotice, ThreadResourcePayload,
    ThreadResourceRefresh,
};
use crate::app_server::{AppServerPushedFrame, AppServerStreamResponse};
use crate::types::{ConversationSummary, ModelSummary, ThreadItem, Turn};
use serde_json::json;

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
    assert!(!live_refresh_should_continue(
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
fn live_refresh_stops_when_user_switches_threads() {
    assert!(live_refresh_should_continue(
        "thread-new",
        Some("thread-new")
    ));
    assert!(!live_refresh_should_continue(
        "thread-new",
        Some("thread-beta")
    ));
    assert!(!live_refresh_should_continue("thread-new", None));
}

#[test]
fn top_app_notice_is_disabled() {
    assert!(top_app_notice().is_none());
}

#[test]
fn local_lifecycle_notices_are_appended_to_selected_thread_only() {
    let turns = vec![Turn {
        user_message: Some("hello".to_string()),
        items: Vec::new(),
        turn_id: Some("turn-1".to_string()),
        work_duration_ms: None,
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
fn stream_frames_trigger_immediate_refresh() {
    let empty = AppServerStreamResponse {
        frames: Vec::new(),
        closed: false,
        error: None,
    };
    let pushed = AppServerStreamResponse {
        frames: vec![AppServerPushedFrame {
            id: None,
            method: "thread/updated".to_string(),
            params: json!({"threadId": "thread-new"}),
        }],
        closed: false,
        error: None,
    };

    assert!(!stream_frames_imply_refresh(None));
    assert!(!stream_frames_imply_refresh(Some(&empty)));
    assert!(stream_frames_imply_refresh(Some(&pushed)));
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
