use super::{
    app_notice, choose_default_model, choose_selected_thread_id, optional_string,
    restart_thread_resource, stale_streaming_status, ThreadResourceRefresh,
};
use crate::components::shell::AppNoticeTone;
use crate::types::{ConversationSummary, ModelSummary};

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
fn app_notice_prefers_errors_over_progress() {
    let notice = app_notice(
        Some("Prompt failed"),
        None,
        None,
        Some("Streaming response..."),
        Some("running"),
    )
    .expect("notice");

    assert_eq!(notice.message, "Prompt failed");
    assert_eq!(notice.tone, AppNoticeTone::Error);
}

#[test]
fn app_notice_hides_stale_streaming_when_thread_is_done() {
    assert!(stale_streaming_status(
        "Streaming response...",
        Some("system error")
    ));
    assert!(app_notice(
        None,
        None,
        None,
        Some("Streaming response..."),
        Some("idle")
    )
    .is_none());
}

#[test]
fn app_notice_shows_active_progress() {
    let notice =
        app_notice(None, None, None, Some("Submitting..."), Some("running")).expect("notice");

    assert_eq!(notice.message, "Submitting...");
    assert_eq!(notice.tone, AppNoticeTone::Info);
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
