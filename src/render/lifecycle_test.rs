use super::{
    lifecycle_notice_divider_label, status_divider_class, status_divider_display_label,
    status_divider_label_class, status_divider_line_class, status_line_class,
};

#[test]
fn status_divider_matches_desktop_shape() {
    assert!(status_divider_class().contains("my-5"));
    assert!(status_divider_class().contains("w-full"));
    assert!(!status_divider_class().contains("px-4"));
    assert!(status_divider_class().contains("gap-3"));
    assert!(status_divider_class().contains("text-[14px]"));
    assert!(status_divider_class().contains("text-muted"));
    assert!(status_divider_line_class().contains("flex-1"));
    assert!(status_divider_line_class().contains("border-t"));
    assert!(status_divider_line_class().contains("border-line"));
    assert!(!status_divider_line_class().contains("border-line-soft"));
    assert!(status_divider_label_class().contains("whitespace-nowrap"));
    assert!(!status_divider_label_class().contains("size-"));
}

#[test]
fn status_line_is_left_aligned_not_a_divider() {
    assert!(status_line_class().contains("px-4"));
    assert!(status_line_class().contains("border-b"));
    assert!(status_line_class().contains("border-line-soft"));
    assert!(status_line_class().contains("text-[14px]"));
    assert!(!status_line_class().contains("flex"));
    assert!(!status_line_class().contains("items-center"));
}

#[test]
fn lifecycle_notice_uses_trimmed_divider_label() {
    assert_eq!(
        lifecycle_notice_divider_label("  Reasoning effort changed to Low  "),
        "Reasoning effort changed to Low"
    );
}

#[test]
fn lifecycle_notice_strips_status_check_prefixes() {
    assert_eq!(
        lifecycle_notice_divider_label("\u{2713} Context automatically compacted"),
        "Context automatically compacted"
    );
    assert_eq!(
        lifecycle_notice_divider_label("\u{2714} Model changed to gpt-5"),
        "Model changed to gpt-5"
    );
    assert_eq!(
        lifecycle_notice_divider_label("\u{2705} Reasoning effort changed to Medium"),
        "Reasoning effort changed to Medium"
    );
    assert_eq!(
        lifecycle_notice_divider_label("\u{2611} Context compacted"),
        "Context compacted"
    );
    assert_eq!(
        lifecycle_notice_divider_label("\u{2713}\u{fe0f} Context compacted"),
        "Context compacted"
    );
    assert_eq!(
        lifecycle_notice_divider_label("\u{2713} - Model changed to gpt-5"),
        "Model changed to gpt-5"
    );
    assert_eq!(
        lifecycle_notice_divider_label("\u{2718}: Turn stopped"),
        "Turn stopped"
    );
}

#[test]
fn status_divider_strips_status_prefixes_for_every_caller() {
    assert_eq!(
        status_divider_display_label("\u{2713} Context automatically compacted"),
        "Context automatically compacted"
    );
    assert_eq!(
        status_divider_display_label("Model changed to gpt-5"),
        "Model changed to gpt-5"
    );
}
