use super::{visibility_change, ScrollMetrics};

#[test]
fn bottom_threshold_accepts_less_than_eighty_pixels() {
    assert!(ScrollMetrics {
        offset: 921.0,
        maximum: 1_000.0,
    }
    .at_bottom());
}

#[test]
fn bottom_threshold_rejects_eighty_pixels() {
    assert!(!ScrollMetrics {
        offset: 920.0,
        maximum: 1_000.0,
    }
    .at_bottom());
}

#[test]
fn repeated_scroll_visibility_does_not_dispatch() {
    assert_eq!(visibility_change(false, false), None);
    assert_eq!(visibility_change(true, true), None);
}

#[test]
fn scroll_visibility_dispatches_only_on_transition() {
    assert_eq!(visibility_change(false, true), Some(true));
    assert_eq!(visibility_change(true, false), Some(false));
}
