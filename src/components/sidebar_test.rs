use super::{group_projects, sidebar_thread_window, MAX_VISIBLE_THREADS_PER_PROJECT};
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
fn many_threads_are_limited_until_show_more() {
    let threads = (0..8)
        .map(|idx| summary(&format!("thread-{idx}"), "/workspace/a", idx))
        .collect::<Vec<_>>();

    let collapsed = sidebar_thread_window(&threads, false);
    assert_eq!(collapsed.visible.len(), MAX_VISIBLE_THREADS_PER_PROJECT);
    assert_eq!(collapsed.hidden_count, 3);
    assert_eq!(collapsed.visible[0].id, "thread-0");
}

#[test]
fn show_more_window_expands_all_threads() {
    let threads = (0..8)
        .map(|idx| summary(&format!("thread-{idx}"), "/workspace/a", idx))
        .collect::<Vec<_>>();

    let expanded = sidebar_thread_window(&threads, true);
    assert_eq!(expanded.visible.len(), 8);
    assert_eq!(expanded.hidden_count, 0);
    assert_eq!(expanded.visible[7].id, "thread-7");
}
