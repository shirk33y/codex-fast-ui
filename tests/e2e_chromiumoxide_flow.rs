use std::fs;
use std::time::{Duration, Instant};

use chromiumoxide::browser::Browser;
use chromiumoxide::cdp::browser_protocol::dom::SetFileInputFilesParams;
use chromiumoxide::Page;
use tokio::time::{sleep, timeout};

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

pub(crate) async fn run_composer_attachments_upload_and_drop(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;

    let result = async {
        let picked_file = harness.artifact_dir.join("picked.png");
        fs::write(&picked_file, b"picked-file")?;
        run_browser_script(
            &page,
            harness,
            "open composer attach dropup",
            "const button=document.querySelector('[data-testid=\"composer-attach-button\"]'); \
             if (!button) throw new Error('missing composer attach button'); \
             button.click();",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "composer attach dropup opens above button",
            "(() => { \
                const button=document.querySelector('[data-testid=\"composer-attach-button\"]'); \
                const menu=document.querySelector('[data-testid=\"composer-attach-menu\"]'); \
                const item=document.querySelector('[data-testid=\"composer-attach-files\"]'); \
                if (!button || !menu || !item || getComputedStyle(menu).display === 'none') return false; \
                const buttonRect=button.getBoundingClientRect(); \
                const menuRect=menu.getBoundingClientRect(); \
                return menu.textContent.includes('Add') \
                    && item.textContent.includes('Files and folders') \
                    && menuRect.bottom <= buttonRect.top \
                    && menuRect.left >= buttonRect.left - 1; \
             })()",
            5,
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "choose composer file attach action",
            "const item=document.querySelector('[data-testid=\"composer-attach-files\"]'); \
             if (!item) throw new Error('missing composer attach files item'); \
             item.click();",
        )
        .await?;
        set_file_input_files(&page, vec![picked_file]).await?;
        wait_for_js_true(
            &page,
            harness,
            "selected image renders as composer thumbnail",
            "document.querySelectorAll('[data-testid=\"composer-attachments\"] [data-testid=\"attachment-thumb\"]').length === 1 && \
             document.querySelector('[data-testid=\"composer-attachments\"] img')?.src === 'data:image/png;base64,cGlja2VkLWZpbGU='",
            10,
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "composer attachment has remove button",
            "document.querySelectorAll('[data-testid=\"composer-attachments\"] [data-testid=\"attachment-remove\"]').length === 1",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "open attachment preview gallery",
            "const thumb=document.querySelector('[data-testid=\"composer-attachments\"] [data-testid=\"attachment-thumb\"]'); \
             if (!thumb) throw new Error('missing attachment thumb'); \
             thumb.click();",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "attachment preview gallery opens with reachable close button",
            "(() => { \
                const gallery=document.querySelector('[data-testid=\"attachment-gallery\"]'); \
                const close=document.querySelector('[data-testid=\"attachment-gallery-close\"]'); \
                if (!gallery || !close) return false; \
                const rect=close.getBoundingClientRect(); \
                return rect.top >= 8 && rect.top <= 24 && rect.right <= window.innerWidth - 8; \
             })()",
            5,
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "close attachment preview gallery with escape",
            "const gallery=document.querySelector('[data-testid=\"attachment-gallery\"]'); \
             if (!gallery) throw new Error('missing attachment gallery'); \
             gallery.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "attachment preview gallery closes after escape",
            "!document.querySelector('[data-testid=\"attachment-gallery\"]')",
            5,
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "reopen attachment preview gallery",
            "const thumb=document.querySelector('[data-testid=\"composer-attachments\"] [data-testid=\"attachment-thumb\"]'); \
             if (!thumb) throw new Error('missing attachment thumb'); \
             thumb.click();",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "attachment preview gallery reopens",
            "document.querySelector('[data-testid=\"attachment-gallery\"]')",
            5,
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "close attachment preview gallery",
            "const close=document.querySelector('[data-testid=\"attachment-gallery-close\"]'); \
             if (!close) throw new Error('missing attachment gallery close'); \
             close.click();",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "attachment preview gallery closes",
            "!document.querySelector('[data-testid=\"attachment-gallery\"]')",
            5,
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "show full-page file drop overlay",
            "const dt=new DataTransfer(); \
             dt.items.add(new File([new TextEncoder().encode('dropped-file')], 'dropped.webp', { type: 'image/webp' })); \
             window.__composerAttachmentDrop = dt; \
             document.dispatchEvent(new DragEvent('dragenter', { \
                bubbles: true, \
                cancelable: true, \
                clientX: Math.floor(window.innerWidth / 2), \
                clientY: Math.floor(window.innerHeight / 2), \
                dataTransfer: dt \
             }));",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "full-page file drop overlay is visible",
            "(() => { \
                const overlay=document.querySelector('[data-testid=\"composer-drag-overlay\"]'); \
                if (!overlay || !overlay.textContent.includes('Drop files here')) return false; \
                const style=getComputedStyle(overlay); \
                const rect=overlay.getBoundingClientRect(); \
                return style.position === 'fixed' \
                    && style.color === 'rgb(34, 211, 238)' \
                    && rect.width === window.innerWidth \
                    && rect.height === window.innerHeight; \
             })()",
            5,
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "drop image on composer",
            "const overlay=document.querySelector('[data-testid=\"composer-drag-overlay\"]'); \
             if (!overlay) throw new Error('missing composer drag overlay'); \
             const dt=window.__composerAttachmentDrop; \
             if (!dt) throw new Error('missing composer attachment data transfer'); \
             overlay.dispatchEvent(new DragEvent('dragover', { bubbles: true, cancelable: true, dataTransfer: dt })); \
             overlay.dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: dt }));",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "dropped image joins composer thumbnails",
            "(() => { \
                const thumbs=[...document.querySelectorAll('[data-testid=\"composer-attachments\"] [data-testid=\"attachment-thumb\"]')]; \
                const labels=thumbs.map((thumb)=>thumb.textContent); \
                const srcs=[...document.querySelectorAll('[data-testid=\"composer-attachments\"] img')].map((img)=>img.src); \
                return thumbs.length === 2 \
                    && labels.some((text)=>text.includes('picked.png')) \
                    && labels.some((text)=>text.includes('dropped.webp')) \
                    && srcs.includes('data:image/webp;base64,ZHJvcHBlZC1maWxl'); \
             })()",
            10,
        )
        .await?;

        submit_prompt_text(&page, "attachments e2e prompt").await?;
        wait_for_body_text(&page, &harness.artifact_dir, "LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE", 30)
            .await?;
        wait_for_js_true(
            &page,
            harness,
            "submitted user message keeps thumbnails without remove buttons",
            "(() => { \
                const group=[...document.querySelectorAll('[data-testid=\"user-attachments\"]')] \
                    .find((candidate)=>{ \
                        const srcs=[...candidate.querySelectorAll('img')].map((img)=>img.src); \
                        return srcs.includes('data:image/png;base64,cGlja2VkLWZpbGU=') \
                            && srcs.includes('data:image/webp;base64,ZHJvcHBlZC1maWxl'); \
                    }); \
                return Boolean(group) \
                    && group.querySelectorAll('[data-testid=\"attachment-thumb\"]').length === 2 \
                    && !group.querySelector('[data-testid=\"attachment-remove\"]') \
                    && !document.querySelector('[data-testid=\"composer-attachments\"]'); \
             })()",
            10,
        )
        .await?;
        assert_fake_log_contains_all(
            harness,
            "turn/start attachment payload",
            &[
                "turn/start",
                "attachments e2e prompt",
                "\"type\": \"image\"",
                "data:image/png;base64,cGlja2VkLWZpbGU=",
                "data:image/webp;base64,ZHJvcHBlZC1maWxl",
            ],
        )
    }
    .await;

    close_case(browser, result, started, "composer-attachments case").await
}

async fn set_file_input_files(page: &Page, files: Vec<std::path::PathBuf>) -> TestResult<()> {
    let input = page
        .find_element(r#"[data-testid="composer-file-input"]"#)
        .await?;
    page.execute(
        SetFileInputFilesParams::builder()
            .files(
                files
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>(),
            )
            .backend_node_id(input.backend_node_id)
            .build()
            .map_err(|error| format!("failed to build file input params: {error}"))?,
    )
    .await?;
    Ok(())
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

async fn wait_for_js_true(
    page: &Page,
    harness: &Harness,
    label: &str,
    expression: &str,
    timeout_secs: u64,
) -> TestResult<()> {
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    let script = format!("() => Boolean({expression})");
    loop {
        let result = timeout(
            Duration::from_secs(5),
            page.evaluate_function(script.clone()),
        )
        .await;
        if let Ok(Ok(value)) = result {
            if value.into_value().unwrap_or(false) {
                return Ok(());
            }
        }
        if Instant::now() >= deadline {
            return assert_js_true(page, harness, label, expression).await;
        }
        sleep(Duration::from_millis(250)).await;
    }
}
