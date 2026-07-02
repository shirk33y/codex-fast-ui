use super::{choose_default_model, choose_selected_thread_id, optional_string};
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
        choose_selected_thread_id(Some("initial".to_string()), &cached, Some(&thread_list));
    assert_eq!(selected.as_deref(), Some("initial"));
}

#[test]
fn falls_back_to_cached_thread_then_server_list() {
    let cached = [summary("cached")];
    let thread_list = [summary("listed")];

    let cached_selected = choose_selected_thread_id(None, &cached, Some(&thread_list));
    assert_eq!(cached_selected.as_deref(), Some("cached"));

    let listed_selected = choose_selected_thread_id(None, &[], Some(&thread_list));
    assert_eq!(listed_selected.as_deref(), Some("listed"));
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
fn optional_string_discards_blank_values() {
    assert_eq!(optional_string("  ".to_string()), None);
    assert_eq!(
        optional_string(" high ".to_string()).as_deref(),
        Some("high")
    );
}
