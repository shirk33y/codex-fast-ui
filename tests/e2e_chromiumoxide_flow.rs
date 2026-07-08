use std::time::{Duration, Instant};

use chromiumoxide::browser::Browser;
use chromiumoxide::Page;
use tokio::time::sleep;

use crate::e2e_chromiumoxide_support::{
    assert_fake_log_contains_all, assert_fake_log_count_exactly, assert_js_true,
    check_live_submit_partial_before_final, check_plain_select, check_searchable_select,
    check_sidebar_thread_menu, click_thread_row, eval_void, open_browser, run_browser_script,
    submit_prompt_text, wait_for_body_text, wait_for_initial_content, wait_for_selected_thread,
    wait_until_body_not_contains, Harness, TestResult, ALPHA_THREAD_ID,
};

async fn open_ready_page(harness: &Harness) -> TestResult<(Browser, Page)> {
    let (browser, page) = open_browser(harness).await?;
    wait_for_initial_content(&page, harness).await?;
    Ok((browser, page))
}

async fn close_case(
    mut browser: Browser,
    result: TestResult<()>,
    started: Instant,
    label: &str,
) -> TestResult<()> {
    let _ = browser.close().await;
    result?;
    eprintln!(
        "[chromiumoxide] {label} {:.2}s",
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

pub(crate) async fn run_composer_and_sidebar_controls(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;

    let result = async {
        assert_js_true(&page, harness, "new chat button is visible",
            "document.querySelector('[data-testid=\"new-chat-button\"]')").await?;
        assert_js_true(&page, harness, "sidebar thread menu exists",
            "document.querySelector('[data-testid=\"sidebar-thread-menu-trigger\"]')").await?;
        assert_js_true(&page, harness, "composer prompt has stable test id",
            "document.querySelector('[data-testid=\"composer-prompt\"]')").await?;
        assert_js_true(&page, harness, "composer send has stable test id",
            "document.querySelector('[data-testid=\"composer-send-button\"]')").await?;
        check_searchable_select(&page, harness, "Model").await?;
        check_plain_select(&page, harness, "Effort").await?;
        check_sidebar_thread_menu(&page, harness).await?;
        assert_js_true(&page, harness, "sidebar initially limits long project rows",
            "document.querySelectorAll('[data-testid=\"sidebar-thread-row\"]').length === 5").await?;
        assert_js_true(&page, harness, "hidden sidebar thread is not rendered before show more",
            "!document.querySelector('[data-thread-id=\"thread-extra-e2e-6\"]')").await?;
        run_browser_script(&page, harness, "show more sidebar rows",
            "const button=document.querySelector('[data-testid=\"sidebar-show-more\"]'); if (!button) throw new Error('missing show more button'); button.click();").await?;
        assert_js_true(&page, harness, "show more reveals hidden sidebar thread",
            "document.querySelector('[data-thread-id=\"thread-extra-e2e-6\"]')").await?;
        assert_js_true(&page, harness, "conversation scroll behavior is instant",
            "getComputedStyle(document.getElementById('thread-scroll')).scrollBehavior !== 'smooth'").await?;
        assert_js_true(&page, harness, "conversation starts near bottom",
            "(() => { const el=document.getElementById('thread-scroll'); return el && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16; })()").await
    }.await;

    close_case(browser, result, started, "composer/sidebar case").await
}

pub(crate) async fn run_existing_thread_submit(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;

    let result = async {
        click_thread_row(&page, &harness.artifact_dir, "thread-beta-e2e").await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, "thread-beta-e2e", 10).await?;
        wait_for_body_text(&page, &harness.artifact_dir, "BETA_THREAD_VISIBLE", 30).await?;
        assert_js_true(&page, harness, "context compaction status divider has no checkmark and visible rules",
            "(() => { const divider=[...document.querySelectorAll('[data-testid=\"status-divider\"]')].find((el)=>el.textContent.includes('Context automatically compacted')); if (!divider || divider.textContent.includes('\u{2713}') || !divider.classList.contains('my-5') || !divider.classList.contains('gap-3')) return false; const lines=[...divider.children].filter((child)=>child.classList.contains('flex-1') && child.classList.contains('border-t') && child.classList.contains('border-line') && !child.classList.contains('border-line-soft')); return lines.length === 2; })()").await?;
        submit_prompt_text(&page, "prompt existing beta").await?;
        wait_for_body_text(&page, &harness.artifact_dir, "EXISTING_THREAD_PROMPT_VISIBLE", 30).await?;
        assert_fake_log_contains_all(harness, "resume before appending existing thread",
            &["thread/resume", "thread-beta-e2e"])?;
        assert_fake_log_count_exactly(harness, "existing thread turn/start",
            &["turn/start", "prompt existing beta"], 1)
    }.await;

    close_case(browser, result, started, "existing-thread case").await
}

pub(crate) async fn run_new_chat_submit_and_append(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;

    let result = async {
        run_browser_script(&page, harness, "click new chat",
            "const btn=document.querySelector('[data-testid=\"new-chat-button\"]'); if(!btn) throw new Error('missing new-chat-button'); btn.click();").await?;
        assert_js_true(&page, harness, "new chat composer remains active",
            "document.querySelector('[data-testid=\"conversation-scroll\"]')?.getAttribute('data-thread-id') === 'new-chat' && document.querySelector('[data-testid=\"composer-prompt\"]')").await?;
        assert_js_true(&page, harness, "top new chat shows project selector",
            "document.querySelector('[data-testid=\"new-chat-project-selector\"]')").await?;
        check_searchable_select(&page, harness, "Project").await?;
        run_browser_script(&page, harness, "project row new chat button keeps project selector visible",
            "const button = document.querySelector('[data-testid=\"sidebar-project-new-chat\"]'); if (!button) throw new Error('missing project new chat'); button.click(); if (!document.querySelector('[data-testid=\"new-chat-project-selector\"]')) throw new Error('project selector disappeared');").await?;
        submit_prompt_text(&page, "new chat e2e prompt").await?;
        wait_for_body_text(&page, &harness.artifact_dir, "NEW_CHAT_ASSISTANT_VISIBLE", 30).await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, "thread-new-e2e", 10).await?;
        assert_fake_log_contains_all(harness, "new thread source",
            &["thread/start", "\"threadSource\": \"user\""])?;
        submit_prompt_text(&page, "new chat second append e2e prompt").await?;
        wait_for_body_text(&page, &harness.artifact_dir, "NEW_CHAT_SECOND_APPEND_VISIBLE", 30).await?;
        assert_fake_log_contains_all(harness, "new thread second append",
            &["turn/", "new chat second append e2e prompt"])
    }.await;

    close_case(browser, result, started, "new-chat case").await
}

pub(crate) async fn run_thread_switching_and_autoscroll(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;

    let result = async {
        eval_void(&page, "document.getElementById('thread-scroll').scrollTop = 0; true;").await?;
        run_browser_script(&page, harness, "rapid thread switching",
            "for (const id of ['thread-beta-e2e','thread-alpha-e2e','thread-beta-e2e','thread-alpha-e2e','thread-beta-e2e']) { const row=document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"'+id+'\"]'); if (!row) throw new Error('missing row during rapid switch: '+id); row.querySelector('[data-testid=\"sidebar-thread-select\"]').click(); }").await?;
        click_thread_row(&page, &harness.artifact_dir, "thread-beta-e2e").await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, "thread-beta-e2e", 10).await?;
        wait_for_body_text(&page, &harness.artifact_dir, "BETA_THREAD_VISIBLE", 30).await?;
        wait_until_body_not_contains(&page, &harness.artifact_dir, "SWITCH_DURING_GENERATION_VISIBLE", 10).await?;
        click_thread_row(&page, &harness.artifact_dir, ALPHA_THREAD_ID).await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, ALPHA_THREAD_ID, 10).await?;
        wait_for_body_text(&page, &harness.artifact_dir, "Alpha history assistant line 33", 30).await?;
        sleep(Duration::from_millis(1000)).await;
        assert_js_true(&page, harness, "switching to a long chat scrolls to bottom",
            "(() => { const el=document.getElementById('thread-scroll'); return el && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16; })()").await
    }.await;

    close_case(browser, result, started, "thread-switching case").await
}

pub(crate) async fn run_switch_during_generation(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;

    let result = async {
        submit_prompt_text(&page, "switch while active alpha e2e prompt").await?;
        click_thread_row(&page, &harness.artifact_dir, "thread-beta-e2e").await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, "thread-beta-e2e", 10).await?;
        click_thread_row(&page, &harness.artifact_dir, ALPHA_THREAD_ID).await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, ALPHA_THREAD_ID, 10).await?;
        wait_for_body_text(
            &page,
            &harness.artifact_dir,
            "SWITCH_DURING_GENERATION_VISIBLE",
            30,
        )
        .await?;
        click_thread_row(&page, &harness.artifact_dir, "thread-beta-e2e").await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, "thread-beta-e2e", 10).await?;
        click_thread_row(&page, &harness.artifact_dir, ALPHA_THREAD_ID).await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, ALPHA_THREAD_ID, 10).await?;
        wait_for_body_text(
            &page,
            &harness.artifact_dir,
            "SWITCH_DURING_GENERATION_VISIBLE",
            30,
        )
        .await
    }
    .await;

    close_case(browser, result, started, "switch-during-generation case").await
}

pub(crate) async fn run_live_partial_before_final(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;
    let result = check_live_submit_partial_before_final(&page, harness).await;
    close_case(browser, result, started, "live-partial-before-final case").await
}
