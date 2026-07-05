use super::{
    composer_is_disabled, empty_thread_message, header_copy_text, notice_class, status_dot_class,
    visible_header_thread_status, AppNoticeTone,
};

#[test]
fn prefers_selected_thread_id_for_copy_payload() {
    let text = header_copy_text(Some("Title"), Some("thread-123"));
    assert_eq!(text.as_deref(), Some("thread-123"));
}

#[test]
fn falls_back_to_title_when_thread_id_is_missing() {
    let text = header_copy_text(Some("Title"), None);
    assert_eq!(text.as_deref(), Some("Title"));
}

#[test]
fn returns_none_when_no_copyable_text_exists() {
    assert_eq!(header_copy_text(None, None), None);
    assert_eq!(header_copy_text(Some("   "), None), None);
}

#[test]
fn status_dot_highlights_active_states() {
    assert!(status_dot_class("running").contains("bg-warn"));
    assert!(status_dot_class("waiting on approval").contains("bg-warn"));
    assert!(status_dot_class("system error").contains("bg-bad"));
    assert!(status_dot_class("idle").contains("bg-muted"));
}

#[test]
fn notice_class_distinguishes_info_and_error() {
    assert!(notice_class(&AppNoticeTone::Info).contains("text-ink"));
    assert!(notice_class(&AppNoticeTone::Error).contains("text-bad"));
}

#[test]
fn visible_header_thread_status_hides_idle() {
    assert_eq!(visible_header_thread_status(None), None);
    assert_eq!(visible_header_thread_status(Some("idle")), None);
    assert_eq!(
        visible_header_thread_status(Some("running")),
        Some("running")
    );
}

#[test]
fn composer_remains_available_after_thread_system_error() {
    assert!(!composer_is_disabled(None, None));
    assert!(composer_is_disabled(Some("thread read failed"), None));
    assert!(composer_is_disabled(None, Some("thread list failed")));
}

#[test]
fn empty_selected_thread_shows_loading_instead_of_missing_data() {
    let message = empty_thread_message(true, Some("thread-123"), None, None, false);

    assert_eq!(message, "Thread is loading.");
}

#[test]
fn empty_idle_thread_is_distinct_from_loading() {
    let message = empty_thread_message(true, Some("thread-123"), Some("idle"), None, false);

    assert_eq!(message, "Thread has no messages yet.");
}

#[test]
fn empty_visible_turns_are_labeled_without_claiming_load_failure() {
    let message = empty_thread_message(false, Some("thread-123"), Some("idle"), None, false);

    assert_eq!(message, "No visible messages yet.");
}

#[test]
fn empty_conversation_list_reports_no_conversations_yet() {
    let message = empty_thread_message(true, None, Some("idle"), None, true);

    assert_eq!(message, "No conversations yet.");
}

#[test]
fn empty_conversation_list_with_error_reports_error_loading_conversations() {
    let message = empty_thread_message(true, None, Some("idle"), Some("boom"), true);

    assert_eq!(message, "Error loading conversations.");
}
