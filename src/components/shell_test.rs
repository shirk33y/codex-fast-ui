use super::{header_copy_text, status_dot_class};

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
