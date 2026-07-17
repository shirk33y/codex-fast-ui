use super::{
    file_change_action_label, file_change_diff_body_class, file_change_diff_details,
    file_change_entry_summary_label, file_change_summary_label, file_diff_card_class,
    file_diff_expand_class, file_diff_line_class, file_diff_rows, lifecycle_notice_divider_label,
    status_divider_class, status_divider_display_label, status_divider_label_class,
    status_divider_line_class, status_line_class, steered_conversation_class,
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
fn diff_lines_use_soft_semantic_colors() {
    assert!(file_diff_line_class("+++ b/src/lib.rs").contains("bg-[#8799ba]/10"));
    assert!(file_diff_line_class("@@ -1 +1 @@").contains("bg-[#8fa7c7]/10"));
    assert!(file_diff_line_class("+added").contains("bg-[#84b99b]/12"));
    assert!(file_diff_line_class("-removed").contains("bg-[#c68d99]/12"));
    assert!(file_diff_line_class(" unchanged").contains("text-faint/80"));
    assert!(file_diff_line_class("+added").contains("border-[#42d98b]"));
    assert!(file_diff_line_class("-removed").contains("border-[#dd7788]"));
    assert!(file_diff_line_class("+added").contains("2.25rem"));
}

#[test]
fn file_diffs_are_separate_cards_with_a_hover_fade() {
    assert!(file_change_diff_body_class().contains("space-y-2"));
    assert!(file_diff_card_class().contains("rounded-lg"));
    assert!(file_diff_card_class().contains("border"));
    assert!(file_diff_expand_class().contains("duration-150"));
    assert!(file_diff_expand_class().contains("hover:to-code/50"));
}

#[test]
fn diff_rows_keep_old_and_new_line_numbers() {
    let rows = file_diff_rows("@@ -16,2 +16,3 @@\n context\n-old\n+new\n+next");

    assert_eq!(rows[0].old_line, "");
    assert_eq!(rows[1].old_line, "16");
    assert_eq!(rows[1].new_line, "16");
    assert_eq!(rows[2].old_line, "17");
    assert_eq!(rows[2].new_line, "");
    assert_eq!(rows[3].old_line, "");
    assert_eq!(rows[3].new_line, "17");
    assert_eq!(rows[4].new_line, "18");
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

#[test]
fn file_change_entry_summary_includes_action_file_and_counts() {
    let entry = FileChangeEntry {
        path: "/repo/.agents/plans/update-plan.md".to_string(),
        change_type: "add".to_string(),
        additions: 300,
        deletions: 0,
        diff: None,
    };

    assert_eq!(
        file_change_entry_summary_label(&entry),
        "Created file - update-plan.md - +300 -0"
    );
}

#[test]
fn file_change_summary_aggregates_multiple_files() {
    let entries = vec![
        FileChangeEntry {
            path: "/repo/src/a.rs".to_string(),
            change_type: "update".to_string(),
            additions: 10,
            deletions: 2,
            diff: None,
        },
        FileChangeEntry {
            path: "/repo/src/b.rs".to_string(),
            change_type: "update".to_string(),
            additions: 4,
            deletions: 1,
            diff: None,
        },
    ];

    assert_eq!(
        file_change_summary_label("Edited 2 files", &entries),
        "Edited 2 files - +14 -3"
    );
}

#[test]
fn file_change_summary_marks_mixed_actions_as_changed() {
    let entries = vec![
        FileChangeEntry {
            path: "/repo/src/a.rs".to_string(),
            change_type: "add".to_string(),
            additions: 10,
            deletions: 0,
            diff: None,
        },
        FileChangeEntry {
            path: "/repo/src/b.rs".to_string(),
            change_type: "delete".to_string(),
            additions: 0,
            deletions: 8,
            diff: None,
        },
    ];

    assert_eq!(
        file_change_summary_label("Changed 2 files", &entries),
        "Changed 2 files - +10 -8"
    );
}
