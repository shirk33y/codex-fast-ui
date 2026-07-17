use super::{
    conversation_actions_menu_class, conversation_actions_menu_root_class,
    conversation_actions_menu_style, group_projects, project_group_class, project_label,
    relative_time_at, show_more_label, sidebar_background_class, sidebar_background_image_class,
    sidebar_class, sidebar_thread_window, thread_row_class, thread_select_class, CODEY_LOGO_SRC,
    MAX_VISIBLE_THREADS_PER_PROJECT, SIDEBAR_BACKGROUND_SRC,
};
use crate::types::ConversationSummary;

fn summary(id: &str, cwd: &str, updated_at: i64) -> ConversationSummary {
    ConversationSummary {
        id: id.to_string(),
        title: format!("thread {id}"),
        preview: String::new(),
        cwd: cwd.to_string(),
        updated_at,
        status: String::new(),
    }
}

#[test]
fn group_projects_sorts_projects_and_threads_by_recency() {
    let projects = group_projects(&[
        summary("old-a", "/workspace/a", 10),
        summary("new-b", "/workspace/b", 30),
        summary("new-a", "/workspace/a", 20),
    ]);

    assert_eq!(projects[0].cwd, "/workspace/b");
    assert_eq!(projects[1].cwd, "/workspace/a");
    assert_eq!(projects[1].threads[0].id, "new-a");
    assert_eq!(projects[1].threads[1].id, "old-a");
}

#[test]
fn sidebar_logo_uses_public_asset_path() {
    assert_eq!(CODEY_LOGO_SRC, "/codey-logo.png");
}

#[test]
fn sidebar_background_uses_smoked_glass_asset_layer() {
    assert_eq!(SIDEBAR_BACKGROUND_SRC, "/sidebar-smoked-glass-bg.jpg");
    assert!(!sidebar_class(false).contains("isolate"));
    assert!(sidebar_class(false).contains("bg-sidebar"));
    assert!(sidebar_background_class().contains("absolute inset-0"));
    assert!(sidebar_background_class().contains("isolate"));
    assert!(!sidebar_background_class().contains("sticky"));
    assert!(sidebar_background_image_class().contains("opacity-35"));
    assert!(sidebar_background_image_class().contains("blur-xl"));
    assert!(sidebar_background_image_class().contains("saturate-125"));
}

#[test]
fn mobile_sidebar_uses_a_fixed_visible_drawer() {
    let class = sidebar_class(true);

    assert!(class.contains("fixed"));
    assert!(class.contains("z-40"));
    assert!(class.contains("flex"));
    assert!(!class.contains("hidden"));
}

#[test]
fn project_drag_targets_have_a_distinct_project_or_insertion_indicator() {
    assert!(project_group_class(true).contains("outline-accent"));
    assert!(!project_group_class(false).contains("outline-accent"));
    assert!(thread_row_class("relative", true).contains("before:bg-accent"));
    assert!(!thread_row_class("relative", false).contains("before:bg-accent"));
}

#[test]
fn many_threads_are_limited_until_show_more() {
    let threads = (0..8)
        .map(|idx| summary(&format!("thread-{idx}"), "/workspace/a", idx))
        .collect::<Vec<_>>();

    let collapsed = sidebar_thread_window(&threads, 0, None);
    assert_eq!(collapsed.visible.len(), MAX_VISIBLE_THREADS_PER_PROJECT);
    assert_eq!(collapsed.hidden_count, 3);
    assert_eq!(collapsed.visible[0].id, "thread-0");
}

#[test]
fn show_more_label_includes_hidden_count() {
    assert_eq!(show_more_label(5), "Show more (5)");
}

#[test]
fn thread_select_reserves_hover_space_for_action_menu() {
    let class = thread_select_class();
    assert!(class.contains("group-hover:pr-8"));
    assert!(class.contains("group-focus-within:pr-8"));
}

#[test]
fn conversation_actions_menu_is_positioned_from_trigger_root() {
    let root_class = conversation_actions_menu_root_class();
    assert!(root_class.contains("relative"));

    let menu_class = conversation_actions_menu_class(true, "fixed");
    assert!(menu_class.contains("fixed"));
    assert!(menu_class.contains("w-32"));
    assert!(menu_class.contains("text-xs"));
    assert!(menu_class.contains("block"));
    assert!(menu_class.contains("isolate"));
    assert_eq!(
        conversation_actions_menu_style("missing-root", false),
        String::new()
    );
    assert!(conversation_actions_menu_style("missing-root", true).contains("left:"));
}

#[test]
fn show_more_window_reveals_one_page_at_a_time() {
    let threads = (0..13)
        .map(|idx| summary(&format!("thread-{idx}"), "/workspace/a", idx))
        .collect::<Vec<_>>();

    let second_page = sidebar_thread_window(&threads, 1, None);
    assert_eq!(
        second_page.visible.len(),
        MAX_VISIBLE_THREADS_PER_PROJECT * 2
    );
    assert_eq!(second_page.hidden_count, 3);
    assert_eq!(second_page.visible[9].id, "thread-9");

    let last_page = sidebar_thread_window(&threads, 2, None);
    assert_eq!(last_page.visible.len(), 13);
    assert_eq!(last_page.hidden_count, 0);
    assert_eq!(last_page.visible[12].id, "thread-12");
}

#[test]
fn selected_thread_expands_visible_window() {
    let threads = (0..13)
        .map(|idx| summary(&format!("thread-{idx}"), "/workspace/a", idx))
        .collect::<Vec<_>>();

    let selected_page = sidebar_thread_window(&threads, 0, Some("thread-11"));

    assert_eq!(selected_page.visible.len(), 13);
    assert_eq!(selected_page.hidden_count, 0);
    assert_eq!(selected_page.visible[11].id, "thread-11");
}

#[test]
fn relative_time_changes_at_minute_boundaries() {
    let now = 1_000_000;

    assert_eq!(relative_time_at(now, now), "now");
    assert_eq!(relative_time_at(now - 59, now), "now");
    assert_eq!(relative_time_at(now - 60, now), "1m");
    assert_eq!(relative_time_at(now - 120, now), "2m");
    assert_eq!(relative_time_at(now - 3_600, now), "1h");
}

#[test]
fn project_label_uses_last_path_segment_or_no_project() {
    assert_eq!(project_label("/workspace/codex-fast-ui"), "codex-fast-ui");
    assert_eq!(project_label("/workspace/codex-fast-ui/"), "codex-fast-ui");
    assert_eq!(project_label(""), "No project");
}
