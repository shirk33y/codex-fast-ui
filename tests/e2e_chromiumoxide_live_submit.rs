#[path = "e2e_chromiumoxide_flow.rs"]
mod e2e_chromiumoxide_flow;
#[path = "e2e_chromiumoxide_support.rs"]
mod e2e_chromiumoxide_support;

use std::{process::Command, time::Instant};

use e2e_chromiumoxide_support::{Harness, TestResult};

fn start_harness(case_name: &str) -> TestResult<Harness> {
    eprintln!("[chromiumoxide] start {case_name}");
    let started = Instant::now();
    let harness = Harness::start(case_name)?;
    eprintln!(
        "[chromiumoxide] ready {case_name} {:.2}s",
        started.elapsed().as_secs_f64()
    );
    Ok(harness)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_composer_and_sidebar_controls() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-composer-and-sidebar-controls")?;
    e2e_chromiumoxide_flow::run_composer_and_sidebar_controls(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_composer_attachments_upload_and_drop() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-composer-attachments-upload-and-drop")?;
    e2e_chromiumoxide_flow::run_composer_attachments_upload_and_drop(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_firefox_composer_attachments() -> TestResult<()> {
    let harness = start_harness("firefox-composer-attachments")?;
    let output = Command::new("node")
        .arg("scripts/e2e/firefox-composer-attachments.mjs")
        .arg(harness.ui_url())
        .output()?;
    if output.status.success() {
        return Ok(());
    }

    Err(format!(
        "Firefox attachment E2E failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    )
    .into())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_existing_thread_submit() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-existing-thread-submit")?;
    e2e_chromiumoxide_flow::run_existing_thread_submit(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_new_chat_submit_and_append() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-new-chat-submit-and-append")?;
    e2e_chromiumoxide_flow::run_new_chat_submit_and_append(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_thread_switching_and_autoscroll() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-thread-switching-and-autoscroll")?;
    e2e_chromiumoxide_flow::run_thread_switching_and_autoscroll(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_switch_during_generation() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-switch-during-generation")?;
    e2e_chromiumoxide_flow::run_switch_during_generation(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_live_partial_before_final() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-live-partial-before-final")?;
    e2e_chromiumoxide_flow::run_live_partial_before_final(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_live_terminal_autoscroll() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-live-terminal-autoscroll")?;
    e2e_chromiumoxide_flow::run_live_terminal_autoscroll(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_file_change_diff_preview() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-file-change-diff-preview")?;
    e2e_chromiumoxide_flow::run_file_change_diff_preview(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_visual_baselines() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-visual-baselines")?;
    e2e_chromiumoxide_flow::run_visual_baselines(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_mobile_navigation_and_thread_actions() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-mobile-navigation-and-thread-actions")?;
    e2e_chromiumoxide_flow::run_mobile_navigation_and_thread_actions(&harness).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "browser e2e; run explicitly"]
async fn e2e_thread_project_drag_targets() -> TestResult<()> {
    let harness = start_harness("chromiumoxide-thread-project-drag-targets")?;
    e2e_chromiumoxide_flow::run_thread_project_drag_targets(&harness).await
}
