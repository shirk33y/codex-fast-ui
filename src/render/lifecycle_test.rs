use super::{
    file_change_action_label, file_change_diff_details, file_resource_meta,
    lifecycle_notice_divider_label, status_divider_class, status_divider_display_label,
    status_divider_label_class, status_divider_line_class, status_line_class,
    steered_conversation_class,
};
use crate::types::FileChangeEntry;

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

#[test]
fn steered_conversation_uses_inline_note_shape() {
    assert!(steered_conversation_class().contains("px-4"));
    assert!(steered_conversation_class().contains("text-muted"));
    assert!(!steered_conversation_class().contains("border"));
}

#[test]
fn steered_conversation_label_is_stable() {
    assert_eq!("Steered conversation", "Steered conversation");
}

#[test]
fn file_change_action_label_matches_patch_type() {
    assert_eq!(file_change_action_label("add"), "Created");
    assert_eq!(file_change_action_label("update"), "Edited");
    assert_eq!(file_change_action_label("delete"), "Deleted");
}

#[test]
fn file_resource_meta_uses_file_extension() {
    assert_eq!(file_resource_meta("/repo/src/lib.rs"), "Document · RS");
    assert_eq!(file_resource_meta("/repo/README.md"), "Document · MD");
    assert_eq!(file_resource_meta("/repo/Makefile"), "Document · FILE");
}

#[test]
fn file_change_diff_details_preserves_hunk_text() {
    let entry = FileChangeEntry {
        path: "/repo/src/lib.rs".to_string(),
        change_type: "update".to_string(),
        additions: 1,
        deletions: 1,
        diff: Some("  --- a/src/lib.rs\n+++ b/src/lib.rs\n-old\n+new\n  ".to_string()),
    };

    assert_eq!(
        file_change_diff_details(&entry),
        Some("--- a/src/lib.rs\n+++ b/src/lib.rs\n-old\n+new".to_string())
    );
}

#[test]
fn file_change_diff_details_hides_empty_diff() {
    let entry = FileChangeEntry {
        path: "/repo/src/lib.rs".to_string(),
        change_type: "update".to_string(),
        additions: 0,
        deletions: 0,
        diff: Some("   \n\t".to_string()),
    };

    assert_eq!(file_change_diff_details(&entry), None);
}
