use super::choose_selected_thread_id;
use crate::types::ConversationSummary;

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
