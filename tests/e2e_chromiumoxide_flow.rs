use std::fs;
use std::time::{Duration, Instant};

use chromiumoxide::browser::Browser;
use chromiumoxide::cdp::browser_protocol::dom::SetFileInputFilesParams;
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchDragEventParams, DispatchDragEventType, DragData, DragDataItem,
};
use chromiumoxide::cdp::browser_protocol::page::{
    EnableParams, EventFileChooserOpened, FileChooserOpenedMode,
    SetInterceptFileChooserDialogParams,
};
use chromiumoxide::Page;
use futures_util::StreamExt;
use serde_json::json;
use tokio::time::{sleep, timeout};

use crate::e2e_chromiumoxide_support::{
    assert_fake_log_contains_all, assert_fake_log_count_exactly, assert_js_true,
    check_live_submit_partial_before_final, check_plain_select, check_searchable_select,
    check_sidebar_thread_menu, click_thread_row, eval_void, open_browser,
    remember_models_for_recent_select, run_browser_script, submit_prompt_text, wait_for_body_text,
    wait_for_initial_content, wait_for_selected_thread, wait_until_body_not_contains, Harness,
    TestResult, ALPHA_THREAD_ID,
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
        remember_models_for_recent_select(&page, harness).await?;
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
            "(() => { const el=document.getElementById('thread-scroll'); return el && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16; })()").await?;
        check_markdown_copy_controls(&page, harness).await
    }.await;

    close_case(browser, result, started, "composer/sidebar case").await
}

async fn check_markdown_copy_controls(page: &Page, harness: &Harness) -> TestResult<()> {
    run_browser_script(
        page,
        harness,
        "stub clipboard for markdown copy controls",
        "Object.defineProperty(navigator, 'clipboard', { \
            configurable: true, \
            value: { \
                writeText: async (text) => { window.__cfuCopiedText = text; return undefined; } \
            } \
        }); \
        window.__cfuCopiedText = '';",
    )
    .await?;
    wait_for_js_true(
        page,
        harness,
        "markdown copy controls render",
        "document.querySelector('[data-testid=\"user-message-copy\"]') \
            && document.querySelector('[data-cfu-copy-kind=\"code\"]') \
            && document.querySelector('[data-cfu-copy-kind=\"table\"]')",
        10,
    )
    .await?;
    assert_js_true(
        page,
        harness,
        "user message copy action is hidden until hover or focus",
        "(() => { \
            const actions=document.querySelector('.cfu-user-message-actions'); \
            return actions && getComputedStyle(actions).opacity === '0'; \
        })()",
    )
    .await?;
    run_browser_script(
        page,
        harness,
        "copy user message",
        "const button=document.querySelector('[data-testid=\"user-message-copy\"]'); \
         if (!button) throw new Error('missing user copy button'); \
         button.focus(); \
         button.click();",
    )
    .await?;
    wait_for_js_true(
        page,
        harness,
        "user message copy shows copied state",
        "document.querySelector('[data-testid=\"user-message-copy\"]')?.classList.contains('is-copied') \
            && !!document.querySelector('[data-testid=\"user-message-copy\"] .cfu-copy-check') \
            && window.__cfuCopiedText.includes('Alpha history user line 00')",
        5,
    )
    .await?;
    sleep(Duration::from_millis(2100)).await;
    assert_js_true(
        page,
        harness,
        "user message copy checkmark resets",
        "!document.querySelector('[data-testid=\"user-message-copy\"]')?.classList.contains('is-copied')",
    )
    .await?;
    assert_js_true(
        page,
        harness,
        "code copy button is always visible",
        "(() => { \
            const button=document.querySelector('[data-cfu-copy-kind=\"code\"]'); \
            if (!button) return false; \
            const style=getComputedStyle(button); \
            return style.display !== 'none' && style.visibility !== 'hidden' && style.opacity !== '0'; \
        })()",
    )
    .await?;
    run_browser_script(
        page,
        harness,
        "copy markdown code block",
        "const button=document.querySelector('[data-cfu-copy-kind=\"code\"]'); \
         if (!button) throw new Error('missing code copy button'); \
         button.click();",
    )
    .await?;
    wait_for_js_true(
        page,
        harness,
        "code copy shows copied state",
        "document.querySelector('[data-cfu-copy-kind=\"code\"]')?.classList.contains('is-copied') \
            && getComputedStyle(document.querySelector('[data-cfu-copy-kind=\"code\"] .cfu-copy-check')).display !== 'none' \
            && getComputedStyle(document.querySelector('[data-cfu-copy-kind=\"code\"] .cfu-copy-icon')).display === 'none' \
            && window.__cfuCopiedText.includes('copy-code-e2e')",
        5,
    )
    .await?;
    assert_js_true(
        page,
        harness,
        "code copy copied state keeps transparent background",
        "(() => { \
            const button=document.querySelector('[data-cfu-copy-kind=\"code\"]'); \
            return button && getComputedStyle(button).backgroundColor === 'rgba(0, 0, 0, 0)'; \
        })()",
    )
    .await?;
    sleep(Duration::from_millis(2100)).await;
    assert_js_true(
        page,
        harness,
        "code copy checkmark resets",
        "!document.querySelector('[data-cfu-copy-kind=\"code\"]')?.classList.contains('is-copied')",
    )
    .await?;
    assert_js_true(
        page,
        harness,
        "table copy action is hidden until table hover or focus",
        "(() => { \
            const button=document.querySelector('[data-cfu-copy-kind=\"table\"]'); \
            return button && getComputedStyle(button).opacity === '0'; \
        })()",
    )
    .await?;
    run_browser_script(
        page,
        harness,
        "copy markdown table",
        "const button=document.querySelector('[data-cfu-copy-kind=\"table\"]'); \
         if (!button) throw new Error('missing table copy button'); \
         button.focus(); \
         button.click();",
    )
    .await?;
    wait_for_js_true(
        page,
        harness,
        "table copy shows copied state",
        "document.querySelector('[data-cfu-copy-kind=\"table\"]')?.classList.contains('is-copied') \
            && getComputedStyle(document.querySelector('[data-cfu-copy-kind=\"table\"] .cfu-copy-check')).display !== 'none' \
            && getComputedStyle(document.querySelector('[data-cfu-copy-kind=\"table\"] .cfu-copy-icon')).display === 'none' \
            && window.__cfuCopiedText.includes('Key\\tValue') \
            && window.__cfuCopiedText.includes('copy\\ttable-e2e')",
        5,
    )
    .await?;
    sleep(Duration::from_millis(2100)).await;
    assert_js_true(
        page,
        harness,
        "table copy checkmark resets",
        "!document.querySelector('[data-cfu-copy-kind=\"table\"]')?.classList.contains('is-copied')",
    )
    .await
}

pub(crate) async fn run_composer_attachments_upload_and_drop(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;

    let result = async {
        let picked_file = harness.artifact_dir.join("picked.png");
        let picked_two_file = harness.artifact_dir.join("picked-two.jpg");
        let cdp_dropped_file = harness.artifact_dir.join("cdp-dropped.png");
        let cdp_dropped_two_file = harness.artifact_dir.join("cdp-dropped-two.webp");
        fs::write(&picked_file, b"picked-file")?;
        fs::write(&picked_two_file, b"picked-two-file")?;
        fs::write(&cdp_dropped_file, b"cdp-dropped-file")?;
        fs::write(&cdp_dropped_two_file, b"cdp-dropped-two-file")?;
        page.find_element(r#"[data-testid="composer-attach-button"]"#)
            .await?
            .click()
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
        let chooser = click_composer_file_attach_and_wait_for_chooser(&page).await?;
        if chooser.mode != FileChooserOpenedMode::SelectMultiple {
            return Err(format!("expected multi-file chooser, got {:?}", chooser.mode).into());
        }
        set_file_input_files(&page, vec![picked_file, picked_two_file]).await?;
        wait_for_js_true(
            &page,
            harness,
            "selected images render as composer thumbnails",
            "(() => { \
                const thumbs=[...document.querySelectorAll('[data-testid=\"composer-attachments\"] [data-testid=\"attachment-thumb\"]')]; \
                const labels=thumbs.map((thumb)=>thumb.textContent); \
                const srcs=[...document.querySelectorAll('[data-testid=\"composer-attachments\"] img')].map((img)=>img.src); \
                return thumbs.length === 2 \
                    && labels.some((text)=>text.includes('picked.png')) \
                    && labels.some((text)=>text.includes('picked-two.jpg')) \
                    && srcs.includes('data:image/png;base64,cGlja2VkLWZpbGU=') \
                    && srcs.includes('data:image/jpeg;base64,cGlja2VkLXR3by1maWxl'); \
             })()",
            10,
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "composer attachments have remove buttons",
            "document.querySelectorAll('[data-testid=\"composer-attachments\"] [data-testid=\"attachment-remove\"]').length === 2",
            5,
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
        install_file_drag_bridge(&page, harness).await?;
        assert_js_true(
            &page,
            harness,
            "production file drag overlay listener is installed",
            "document.documentElement.dataset.cfuFileDragOverlayInstalled === 'true'",
        )
        .await?;
        dispatch_file_drag(
            &page,
            harness,
            "show full-page file drop overlay before escape",
            "cancel",
            Some("[data-testid=\"conversation-scroll\"]"),
            &["dragenter"],
            false,
            json!([{ "name": "canceled.gif", "type": "image/gif", "text": "canceled-file" }]),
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
                return !overlay.classList.contains('hidden') \
                    && style.position === 'fixed' \
                    && rect.left <= 1 \
                    && rect.top <= 1 \
                    && rect.width >= window.innerWidth - 1 \
                    && rect.height >= window.innerHeight - 8; \
             })()",
            5,
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "cancel file drop with escape",
            "document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true, cancelable: true }));",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "escape hides file drop overlay",
            "document.querySelector('[data-testid=\"composer-drag-overlay\"]')?.classList.contains('hidden')",
            5,
        )
        .await?;
        dispatch_file_drag(
            &page,
            harness,
            "drop after escape stays canceled",
            "cancel",
            Some("[data-testid=\"composer-drop-zone\"]"),
            &["dragover", "drop"],
            true,
            json!([]),
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "canceled drop does not add attachment",
            "document.querySelectorAll('[data-testid=\"composer-attachments\"] [data-testid=\"attachment-thumb\"]').length === 2 \
             && !document.body.textContent.includes('canceled.gif') \
             && document.querySelector('[data-testid=\"composer-drag-overlay\"]')?.classList.contains('hidden')",
            5,
        )
        .await?;
        dispatch_file_drag(
            &page,
            harness,
            "show full-page file drop overlay",
            "drop",
            Some("[data-testid=\"conversation-scroll\"]"),
            &["dragenter"],
            false,
            json!([
                { "name": "dropped.webp", "type": "image/webp", "text": "dropped-file" },
                { "name": "dropped-two.gif", "type": "image/gif", "text": "dropped-two-file" }
            ]),
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "full-page file drop overlay is visible again",
            "!document.querySelector('[data-testid=\"composer-drag-overlay\"]')?.classList.contains('hidden')",
            5,
        )
        .await?;
        dispatch_file_drag(
            &page,
            harness,
            "drop image on composer",
            "drop",
            Some("[data-testid=\"composer-drag-overlay\"]"),
            &["dragover", "drop"],
            true,
            json!([]),
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "dropped images join composer thumbnails and overlay disappears",
            "(() => { \
                const thumbs=[...document.querySelectorAll('[data-testid=\"composer-attachments\"] [data-testid=\"attachment-thumb\"]')]; \
                const labels=thumbs.map((thumb)=>thumb.textContent); \
                const srcs=[...document.querySelectorAll('[data-testid=\"composer-attachments\"] img')].map((img)=>img.src); \
                return document.querySelector('[data-testid=\"composer-drag-overlay\"]')?.classList.contains('hidden') \
                    && thumbs.length === 4 \
                    && labels.some((text)=>text.includes('picked.png')) \
                    && labels.some((text)=>text.includes('picked-two.jpg')) \
                    && labels.some((text)=>text.includes('dropped.webp')) \
                    && labels.some((text)=>text.includes('dropped-two.gif')) \
                    && srcs.includes('data:image/png;base64,cGlja2VkLWZpbGU=') \
                    && srcs.includes('data:image/jpeg;base64,cGlja2VkLXR3by1maWxl') \
                    && srcs.includes('data:image/webp;base64,ZHJvcHBlZC1maWxl') \
                    && srcs.includes('data:image/gif;base64,ZHJvcHBlZC10d28tZmlsZQ=='); \
             })()",
            10,
        )
        .await?;
        dispatch_cdp_file_drag(
            &page,
            vec![cdp_dropped_file, cdp_dropped_two_file],
            "[data-testid=\"conversation-scroll\"]",
            "[data-testid=\"composer-drag-overlay\"]",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "cdp dropped images join composer thumbnails and overlay disappears",
            "(() => { \
                const thumbs=[...document.querySelectorAll('[data-testid=\"composer-attachments\"] [data-testid=\"attachment-thumb\"]')]; \
                const labels=thumbs.map((thumb)=>thumb.textContent); \
                const srcs=[...document.querySelectorAll('[data-testid=\"composer-attachments\"] img')].map((img)=>img.src); \
                return document.querySelector('[data-testid=\"composer-drag-overlay\"]')?.classList.contains('hidden') \
                    && thumbs.length === 6 \
                    && labels.some((text)=>text.includes('cdp-dropped.png')) \
                    && labels.some((text)=>text.includes('cdp-dropped-two.webp')) \
                    && srcs.includes('data:image/png;base64,Y2RwLWRyb3BwZWQtZmlsZQ==') \
                    && srcs.includes('data:image/webp;base64,Y2RwLWRyb3BwZWQtdHdvLWZpbGU='); \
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
                            && srcs.includes('data:image/jpeg;base64,cGlja2VkLXR3by1maWxl') \
                            && srcs.includes('data:image/webp;base64,ZHJvcHBlZC1maWxl') \
                            && srcs.includes('data:image/gif;base64,ZHJvcHBlZC10d28tZmlsZQ==') \
                            && srcs.includes('data:image/png;base64,Y2RwLWRyb3BwZWQtZmlsZQ==') \
                            && srcs.includes('data:image/webp;base64,Y2RwLWRyb3BwZWQtdHdvLWZpbGU='); \
                    }); \
                return Boolean(group) \
                    && group.querySelectorAll('[data-testid=\"attachment-thumb\"]').length === 6 \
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
                "data:image/jpeg;base64,cGlja2VkLXR3by1maWxl",
                "data:image/webp;base64,ZHJvcHBlZC1maWxl",
                "data:image/gif;base64,ZHJvcHBlZC10d28tZmlsZQ==",
                "data:image/png;base64,Y2RwLWRyb3BwZWQtZmlsZQ==",
                "data:image/webp;base64,Y2RwLWRyb3BwZWQtdHdvLWZpbGU=",
            ],
        )
    }
    .await;

    close_case(browser, result, started, "composer-attachments case").await
}

async fn click_composer_file_attach_and_wait_for_chooser(
    page: &Page,
) -> TestResult<EventFileChooserOpened> {
    let input = page
        .find_element(r#"[data-testid="composer-file-input"]"#)
        .await?;
    page.execute(
        EnableParams::builder()
            .enable_file_chooser_opened_event(true)
            .build(),
    )
    .await?;
    page.execute(SetInterceptFileChooserDialogParams::new(true))
        .await?;
    let mut chooser_events = page.event_listener::<EventFileChooserOpened>().await?;

    page.find_element(r#"[data-testid="composer-attach-files"]"#)
        .await?
        .click()
        .await?;

    let chooser = timeout(Duration::from_secs(5), chooser_events.next())
        .await
        .map_err(|_| "timed out waiting for Page.fileChooserOpened after composer attach click")?
        .ok_or("file chooser event stream ended before Page.fileChooserOpened")?;
    page.execute(SetInterceptFileChooserDialogParams::new(false))
        .await?;

    if chooser.backend_node_id != Some(input.backend_node_id) {
        return Err(format!(
            "file chooser opened for unexpected node: expected {:?}, got {:?}",
            input.backend_node_id, chooser.backend_node_id
        )
        .into());
    }

    Ok((*chooser).clone())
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

async fn dispatch_cdp_file_drag(
    page: &Page,
    files: Vec<std::path::PathBuf>,
    enter_selector: &str,
    drop_selector: &str,
) -> TestResult<()> {
    let (enter_x, enter_y) = element_center(page, enter_selector).await?;
    let data = DragData::builder()
        .items(vec![DragDataItem::new("text/plain", "")])
        .files(
            files
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>(),
        )
        .drag_operations_mask(1)
        .build()
        .map_err(|error| format!("failed to build drag data: {error}"))?;

    page.execute(DispatchDragEventParams::new(
        DispatchDragEventType::DragEnter,
        enter_x,
        enter_y,
        data.clone(),
    ))
    .await?;
    let (drop_x, drop_y) = element_center(page, drop_selector).await?;
    page.execute(DispatchDragEventParams::new(
        DispatchDragEventType::DragOver,
        drop_x,
        drop_y,
        data.clone(),
    ))
    .await?;
    page.execute(DispatchDragEventParams::new(
        DispatchDragEventType::Drop,
        drop_x,
        drop_y,
        data,
    ))
    .await?;
    Ok(())
}

async fn element_center(page: &Page, selector: &str) -> TestResult<(f64, f64)> {
    let selector = serde_json::to_string(selector)?;
    let script = format!(
        "() => {{ \
            const el=document.querySelector({selector}); \
            if (!el) throw new Error('missing element for CDP drag: ' + {selector}); \
            const rect=el.getBoundingClientRect(); \
            return JSON.stringify({{ x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 }}); \
        }}"
    );
    let raw: String = timeout(Duration::from_secs(5), page.evaluate_function(script))
        .await
        .map_err(|_| "timed out resolving element center for CDP drag")??
        .into_value()?;
    let value: serde_json::Value = serde_json::from_str(&raw)?;
    let x = value
        .get("x")
        .and_then(|value| value.as_f64())
        .ok_or("missing x in element center")?;
    let y = value
        .get("y")
        .and_then(|value| value.as_f64())
        .ok_or("missing y in element center")?;
    Ok((x, y))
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

const FILE_DRAG_BRIDGE_SCRIPT: &str = r#"
(() => {
  if (window.__cfuTestDragBridgeInstalled) {
    document.documentElement.dataset.cfuTestDragBridge = "ready";
    return;
  }
  window.__cfuTestDragBridgeInstalled = true;
  const transfers = new Map();
  const encoder = new TextEncoder();
  const transferStatus = (transfer) => JSON.stringify({
    types: Array.from(transfer?.types || []),
    itemKinds: Array.from(transfer?.items || []).map((item) => item.kind),
    files: transfer?.files?.length || 0,
  });
  const refreshStatus = () => {
    document.documentElement.dataset.cfuFileDragOverlayInstalled =
      String(window.__cfuFileDragOverlayInstalled === true);
  };
  const recordSeen = (event) => {
    document.documentElement.dataset.cfuTestDragSeen = transferStatus(event.dataTransfer);
  };

  const createTransfer = (files) => {
    const transfer = new DataTransfer();
    for (const file of files || []) {
      const bytes = file.bytes
        ? Uint8Array.from(file.bytes)
        : encoder.encode(file.text || "");
      transfer.items.add(new File([bytes], file.name, { type: file.type || "" }));
    }
    return transfer;
  };

  const createDragEvent = (type, transfer) => {
    const event = new DragEvent(type, {
      bubbles: true,
      cancelable: true,
      clientX: Math.floor(window.innerWidth / 2),
      clientY: Math.floor(window.innerHeight / 2),
      dataTransfer: transfer,
    });
    if (event.dataTransfer !== transfer) {
      Object.defineProperty(event, "dataTransfer", { value: transfer });
    }
    return event;
  };

  window.addEventListener("__cfu-test-file-drag", (event) => {
    try {
      delete document.documentElement.dataset.cfuTestDragBridgeError;
      const detail = event.detail || {};
      const key = detail.key || "default";
      let transfer = detail.reuse ? transfers.get(key) : null;
      if (!transfer) {
        transfer = createTransfer(detail.files || []);
        transfers.set(key, transfer);
      }
      const target = detail.targetSelector
        ? document.querySelector(detail.targetSelector)
        : document;
      if (!target) {
        throw new Error(`missing drag target: ${detail.targetSelector}`);
      }
      for (const type of detail.types || []) {
        const dragEvent = createDragEvent(type, transfer);
        document.documentElement.dataset.cfuTestDragDispatched = transferStatus(dragEvent.dataTransfer);
        target.dispatchEvent(dragEvent);
      }
      refreshStatus();
    } catch (error) {
      document.documentElement.dataset.cfuTestDragBridgeError =
        error instanceof Error ? error.message : String(error);
    }
  });

  document.addEventListener("dragenter", recordSeen, true);
  document.addEventListener("dragover", recordSeen, true);
  document.addEventListener("drop", recordSeen, true);
  refreshStatus();
  document.documentElement.dataset.cfuTestDragBridge = "ready";
})();
"#;

async fn install_file_drag_bridge(page: &Page, harness: &Harness) -> TestResult<()> {
    let source = serde_json::to_string(FILE_DRAG_BRIDGE_SCRIPT)?;
    run_browser_script(
        page,
        harness,
        "install file drag bridge",
        &format!(
            "const script=document.createElement('script'); \
             script.textContent={source}; \
             document.documentElement.appendChild(script); \
             script.remove();"
        ),
    )
    .await?;
    wait_for_js_true(
        page,
        harness,
        "file drag bridge is installed",
        "document.documentElement.dataset.cfuTestDragBridge === 'ready'",
        5,
    )
    .await
}

async fn dispatch_file_drag(
    page: &Page,
    harness: &Harness,
    label: &str,
    key: &str,
    target_selector: Option<&str>,
    types: &[&str],
    reuse: bool,
    files: serde_json::Value,
) -> TestResult<()> {
    let detail = json!({
        "key": key,
        "targetSelector": target_selector,
        "types": types,
        "reuse": reuse,
        "files": files,
    });
    run_browser_script(
        page,
        harness,
        label,
        &format!(
            "window.dispatchEvent(new CustomEvent('__cfu-test-file-drag', {{ detail: {detail} }})); \
             const error=document.documentElement.dataset.cfuTestDragBridgeError; \
             if (error) throw new Error(error);"
        ),
    )
    .await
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
