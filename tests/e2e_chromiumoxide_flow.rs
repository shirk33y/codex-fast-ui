use std::time::{Duration, Instant};
use std::{fs, path::PathBuf};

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
    assert_clickable_elements_in_viewport, assert_fake_log_contains_all,
    assert_fake_log_count_exactly, assert_js_true, check_live_submit_partial_before_final,
    check_plain_select, check_searchable_select, check_sidebar_thread_menu, click_thread_row,
    eval_void, normalize_visual_snapshots, open_browser, open_browser_with_viewport,
    open_mobile_browser, remember_models_for_recent_select, run_browser_script, submit_prompt_text,
    wait_fake_log_contains_all, wait_for_body_text, wait_for_initial_content,
    wait_for_selected_thread, wait_until_body_not_contains, write_visual_snapshot, Harness,
    TestResult, ALPHA_THREAD_ID,
};

async fn open_ready_page(harness: &Harness) -> TestResult<(Browser, Page)> {
    let (browser, page) = open_browser(harness).await?;
    wait_for_initial_content(&page, harness).await?;
    Ok((browser, page))
}

async fn open_ready_mobile_page(harness: &Harness) -> TestResult<(Browser, Page)> {
    let (browser, page) = open_mobile_browser(harness).await?;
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
    let _ = browser.wait().await;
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
        assert_js_true(&page, harness, "sidebar initially limits rows within the long project",
            "(() => { const alpha=document.querySelector('[data-thread-id=\"thread-alpha-e2e\"]'); const project=alpha?.closest('[data-project-cwd]'); return Boolean(project && project.querySelectorAll('[data-testid=\"sidebar-thread-row\"]').length === 5 && document.querySelector('[data-testid=\"sidebar-show-more\"]')); })()").await?;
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

pub(crate) async fn run_mobile_navigation_and_thread_actions(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_mobile_page(harness).await?;

    let result = async {
        assert_js_true(
            &page,
            harness,
            "mobile viewport and drawer trigger render",
            "window.innerWidth <= 390 && document.querySelector('[data-testid=\"mobile-sidebar-toggle\"]') && getComputedStyle(document.querySelector('[data-testid=\"sidebar\"]')).display === 'none'",
        )
        .await?;
        assert_clickable_elements_in_viewport(
            &page,
            harness,
            "mobile header and composer controls stay clickable in the viewport",
            "[data-testid=\"mobile-sidebar-toggle\"], [data-testid=\"header-thread-menu-trigger\"], [data-testid=\"composer-prompt\"], [data-testid=\"composer-send-button\"]",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "mobile document has no horizontal overflow",
            "document.documentElement.scrollWidth <= window.innerWidth",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "open mobile sidebar",
            "document.querySelector('[data-testid=\"mobile-sidebar-toggle\"]')?.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "mobile sidebar opens as a drawer",
            "(() => { const sidebar=document.querySelector('[data-testid=\"sidebar\"]'); const backdrop=document.querySelector('[data-testid=\"mobile-sidebar-backdrop\"]'); if (!sidebar || !backdrop || getComputedStyle(sidebar).display === 'none') return false; const sidebarRect=sidebar.getBoundingClientRect(); const backdropRect=backdrop.getBoundingClientRect(); return sidebarRect.left === 0 && sidebarRect.right <= window.innerWidth && sidebarRect.height === window.innerHeight && backdropRect.width === window.innerWidth && backdropRect.height === window.innerHeight; })()",
        )
        .await?;
        assert_clickable_elements_in_viewport(
            &page,
            harness,
            "opened hamburger stays above the drawer backdrop",
            "[data-testid=\"mobile-sidebar-toggle\"]",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "close mobile sidebar through backdrop before reopen",
            "document.querySelector('[data-testid=\"mobile-sidebar-backdrop\"]')?.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "hamburger drawer closes through backdrop",
            "getComputedStyle(document.querySelector('[data-testid=\"sidebar\"]')).display === 'none'",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "reopen mobile sidebar through hamburger",
            "document.querySelector('[data-testid=\"mobile-sidebar-toggle\"]')?.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "hamburger reopens drawer after close",
            "getComputedStyle(document.querySelector('[data-testid=\"sidebar\"]')).display !== 'none'",
        )
        .await?;
        click_thread_row(&page, &harness.artifact_dir, "thread-loading-e2e").await?;
        wait_for_js_true(
            &page,
            harness,
            "loading mobile thread keeps header controls",
            "(() => { const spinner=document.querySelector('[data-testid=\"thread-loading-spinner\"]'); const header=document.querySelector('[data-testid=\"thread-header-bar\"]'); return Boolean(spinner && header?.textContent.includes('Loading thread') && document.querySelector('[data-testid=\"mobile-sidebar-toggle\"]') && document.querySelector('[data-testid=\"header-thread-menu-trigger\"]')); })()",
            1,
        )
        .await?;
        assert_clickable_elements_in_viewport(
            &page,
            harness,
            "loading mobile thread header controls stay clickable",
            "[data-testid=\"mobile-sidebar-toggle\"], [data-testid=\"header-thread-menu-trigger\"]",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "open loading thread actions menu",
            "document.querySelector('[data-testid=\"header-thread-menu-trigger\"]')?.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "loading thread exposes rename action",
            "!!document.querySelector('[data-testid=\"header-thread-menu\"] [data-testid=\"conversation-rename\"]')",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "reopen mobile sidebar after loading thread",
            "document.querySelector('[data-testid=\"mobile-sidebar-toggle\"]')?.click();",
        )
        .await?;
        click_thread_row(&page, &harness.artifact_dir, "thread-beta-e2e").await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, "thread-beta-e2e", 10).await?;
        assert_js_true(
            &page,
            harness,
            "mobile sidebar closes after thread navigation",
            "getComputedStyle(document.querySelector('[data-testid=\"sidebar\"]')).display === 'none'",
        )
        .await?;
        let long_mobile_prompt = format!("https://example.test/{}", "a".repeat(800));
        submit_prompt_text(&page, &long_mobile_prompt).await?;
        wait_for_body_text(
            &page,
            &harness.artifact_dir,
            &long_mobile_prompt,
            10,
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "long mobile user bubble stays inside the conversation viewport",
            "(() => { const scroll=document.querySelector('[data-testid=\"conversation-scroll\"]'); const bubble=[...document.querySelectorAll('[data-testid=\"user-message-bubble\"]')].at(-1); if (!scroll || !bubble) return false; const scrollBox=scroll.getBoundingClientRect(); const bubbleBox=bubble.getBoundingClientRect(); return bubble.scrollWidth <= bubble.clientWidth && bubbleBox.left >= scrollBox.left && bubbleBox.right <= scrollBox.right; })()",
        )
        .await?;

        select_mobile_option(&page, harness, "Model", "E2E Coder").await?;
        assert_js_true(
            &page,
            harness,
            "mobile model selection is reflected",
            "document.querySelector('button[aria-label=\"Model\"]')?.textContent.includes('E2E Coder')",
        )
        .await?;
        select_mobile_option(&page, harness, "Effort", "High").await?;
        assert_js_true(
            &page,
            harness,
            "mobile effort selection is reflected",
            "document.querySelector('button[aria-label=\"Effort\"]')?.textContent.includes('High')",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "header actions belong to the selected mobile thread",
            "!!document.getElementById('header-thread-menu-thread-beta-e2e')",
            5,
        )
        .await?;

        run_browser_script(
            &page,
            harness,
            "open header rename menu",
            "document.querySelector('[data-testid=\"header-thread-menu-trigger\"]')?.click();",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "open mobile rename input",
            "document.querySelector('[data-testid=\"header-thread-menu\"] [data-testid=\"conversation-rename\"]')?.click();",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "rename mobile thread",
            "const input=document.querySelector('[data-testid=\"conversation-rename-input\"]'); if (!input) throw new Error('missing rename input'); input.value='Mobile renamed thread'; input.dispatchEvent(new Event('input', { bubbles:true })); document.querySelector('[data-testid=\"conversation-rename-save\"]')?.click();",
        )
        .await?;
        wait_fake_log_contains_all(
            harness,
            "mobile rename request",
            &["thread/name/set", "thread-beta-e2e", "Mobile renamed thread"],
        )
        .await?;
        wait_for_body_text(
            &page,
            &harness.artifact_dir,
            "Mobile renamed thread",
            10,
        )
        .await?;

        run_browser_script(
            &page,
            harness,
            "reopen mobile sidebar for renamed row",
            "document.querySelector('[data-testid=\"mobile-sidebar-toggle\"]')?.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "renamed title appears in mobile sidebar",
            "[...document.querySelectorAll('[data-testid=\"sidebar-thread-row\"]')].some((row) => row.textContent.includes('Mobile renamed thread'))",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "decline logo reload confirmation",
            "window.__cfuConfirmCalls=0; window.confirm=() => { window.__cfuConfirmCalls += 1; return false; }; document.querySelector('[data-testid=\"sidebar-logo-reload\"]')?.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "logo uses native confirmation before reload",
            "window.__cfuConfirmCalls === 1",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "close mobile sidebar through backdrop",
            "document.querySelector('[data-testid=\"mobile-sidebar-backdrop\"]')?.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "mobile sidebar backdrop closes drawer",
            "getComputedStyle(document.querySelector('[data-testid=\"sidebar\"]')).display === 'none'",
        )
        .await?;
        Ok(())
    }
    .await;

    close_case(browser, result, started, "mobile navigation/actions case").await
}

pub(crate) async fn run_thread_project_drag_targets(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;

    let result = async {
        drag_thread_start(&page, harness, "thread-alpha-e2e").await?;
        run_browser_script(
            &page,
            harness,
            "hover project header drag target",
            "const target=document.querySelector('[data-project-cwd=\"/workspace/jisp\"]'); if (!target) throw new Error('missing jisp target'); target.dispatchEvent(new DragEvent('dragover', { bubbles:true, cancelable:true, dataTransfer:new DataTransfer() }));",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "project header highlights as a drop target",
            "document.querySelector('[data-project-cwd=\"/workspace/jisp\"]')?.className.includes('outline-accent')",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "drop thread on project header",
            "const target=document.querySelector('[data-project-cwd=\"/workspace/jisp\"]'); target.dispatchEvent(new DragEvent('drop', { bubbles:true, cancelable:true, dataTransfer:new DataTransfer() }));",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "thread moves to project header target",
            "document.querySelector('[data-thread-id=\"thread-alpha-e2e\"]')?.closest('[data-project-cwd]')?.getAttribute('data-project-cwd') === '/workspace/jisp'",
            5,
        )
        .await?;

        drag_thread_start(&page, harness, "thread-beta-e2e").await?;
        run_browser_script(
            &page,
            harness,
            "hover thread insertion drag target",
            "const target=document.querySelector('[data-thread-id=\"thread-extra-e2e-0\"]'); if (!target) throw new Error('missing thread insertion target'); target.dispatchEvent(new DragEvent('dragover', { bubbles:true, cancelable:true, dataTransfer:new DataTransfer() }));",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "thread row shows insertion indicator",
            "document.querySelector('[data-thread-id=\"thread-extra-e2e-0\"]')?.className.includes('before:bg-accent')",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "drop thread on insertion target",
            "const target=document.querySelector('[data-thread-id=\"thread-extra-e2e-0\"]'); target.dispatchEvent(new DragEvent('drop', { bubbles:true, cancelable:true, dataTransfer:new DataTransfer() }));",
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "thread moves to insertion target project",
            "document.querySelector('[data-thread-id=\"thread-beta-e2e\"]')?.closest('[data-project-cwd]')?.getAttribute('data-project-cwd') !== '/workspace/jisp'",
            5,
        )
        .await?;

        eval_void(&page, "location.reload()") .await?;
        wait_for_initial_content(&page, harness).await?;
        wait_for_js_true(
            &page,
            harness,
            "project moves persist after reload",
            "document.querySelector('[data-thread-id=\"thread-alpha-e2e\"]')?.closest('[data-project-cwd]')?.getAttribute('data-project-cwd') === '/workspace/jisp' && document.querySelector('[data-thread-id=\"thread-beta-e2e\"]')?.closest('[data-project-cwd]')?.getAttribute('data-project-cwd') !== '/workspace/jisp'",
            5,
        )
        .await?;
        Ok(())
    }
    .await;

    close_case(browser, result, started, "thread project drag targets case").await
}

async fn drag_thread_start(page: &Page, harness: &Harness, thread_id: &str) -> TestResult<()> {
    let thread_id_json = serde_json::to_string(thread_id)?;
    let script = format!(
        "const id={thread_id_json}; const source=document.querySelector(`[data-thread-id=\"${{id}}\"]`); if (!source) throw new Error('missing drag source: '+id); source.dispatchEvent(new DragEvent('dragstart', {{ bubbles:true, cancelable:true, dataTransfer:new DataTransfer() }}));"
    );
    run_browser_script(
        page,
        harness,
        &format!("start drag for {thread_id}"),
        &script,
    )
    .await?;
    sleep(Duration::from_millis(150)).await;
    Ok(())
}

async fn select_mobile_option(
    page: &Page,
    harness: &Harness,
    label: &str,
    option_label: &str,
) -> TestResult<()> {
    let label_json = serde_json::to_string(label)?;
    let option_json = serde_json::to_string(option_label)?;
    let script = format!(
        "const label={label_json}; const trigger=document.querySelector(`button[aria-label=\"${{label}}\"]`); if (!trigger) throw new Error('missing select trigger: '+label); trigger.click();"
    );
    run_browser_script(
        page,
        harness,
        &format!("open mobile {label} select"),
        &script,
    )
    .await?;
    assert_js_true(
        page,
        harness,
        &format!("mobile {label} popup and target option stay clickable in viewport"),
        &format!(
            "(() => {{ const popup=document.querySelector('[data-testid=\"composer-popup-select\"]'); const option=[...document.querySelectorAll('[data-testid=\"composer-select-option\"]')].find((item) => item.textContent.trim() === {option_json}); if (!popup || !option) return false; const popupRect=popup.getBoundingClientRect(); const optionRect=option.getBoundingClientRect(); const topElement=document.elementFromPoint(optionRect.left + optionRect.width / 2, optionRect.top + optionRect.height / 2); return popupRect.left >= 0 && popupRect.right <= window.innerWidth && popupRect.top >= 0 && popupRect.bottom <= window.innerHeight && optionRect.left >= 0 && optionRect.right <= window.innerWidth && optionRect.top >= 0 && optionRect.bottom <= window.innerHeight && Boolean(topElement && (topElement === option || option.contains(topElement))); }})"
        ),
    )
    .await?;
    let select_script = format!(
        "const label={option_json}; const option=[...document.querySelectorAll('[data-testid=\"composer-select-option\"]')].find((item) => item.textContent.trim() === label); if (!option) throw new Error('missing option: '+label); option.click();"
    );
    run_browser_script(
        page,
        harness,
        &format!("select mobile {option_label}"),
        &select_script,
    )
    .await?;
    sleep(Duration::from_millis(150)).await;
    Ok(())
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
    wait_for_js_true(
        page,
        harness,
        "long markdown code block has a six-line fade toggle",
        "(() => { \
            const pre=document.querySelector('.cfu-code-wrap pre'); \
            const button=document.querySelector('.cfu-code-expand'); \
            if (!pre || !button) return false; \
            const maxHeight=parseFloat(pre.style.maxHeight || '0'); \
            return pre.scrollHeight > pre.clientHeight && maxHeight > 0 \
              && button.offsetWidth === pre.parentElement.clientWidth && button.offsetHeight >= 32; \
        })()",
        5,
    )
    .await?;
    run_browser_script(
        page,
        harness,
        "expand markdown code block to sixteen lines",
        "const pre=document.querySelector('.cfu-code-wrap pre'); const button=document.querySelector('.cfu-code-expand'); if (!pre || !button) throw new Error('missing code expand control'); window.__cfuCodeCompactHeight=parseFloat(pre.style.maxHeight); button.click();",
    )
    .await?;
    assert_js_true(
        page,
        harness,
        "markdown code block expands to sixteen lines",
        "(() => { \
            const pre=document.querySelector('.cfu-code-wrap pre'); \
            const lineHeight=parseFloat(getComputedStyle(pre).lineHeight); \
            return pre?.classList.contains('cfu-code-full') \
              && parseFloat(pre.style.maxHeight) >= window.__cfuCodeCompactHeight + lineHeight * 9; \
        })()",
    )
    .await?;
    run_browser_script(
        page,
        harness,
        "scroll expanded markdown code block to its bottom",
        "const pre=document.querySelector('.cfu-code-wrap pre'); if (!pre) throw new Error('missing code block'); pre.scrollTop=pre.scrollHeight; pre.dispatchEvent(new Event('scroll'));",
    )
    .await?;
    assert_js_true(
        page,
        harness,
        "expanded markdown code block accepts bottom scroll",
        "(() => { const pre=document.querySelector('.cfu-code-wrap pre'); return Boolean(pre && pre.scrollHeight > pre.clientHeight && pre.scrollTop + pre.clientHeight >= pre.scrollHeight - 2); })()",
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
        assert_js_true(
            &page,
            harness,
            "native file chooser keeps both selected browser files",
            "(() => { const input=document.querySelector('[data-testid=\"composer-file-input\"]'); const names=[...(input?.files || [])].map((file) => file.name); return names.length === 2 && names.includes('picked.png') && names.includes('picked-two.jpg'); })()",
        )
        .await?;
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
        assert_js_true(
            &page,
            harness,
            "long thread switches directly to its bottom",
            "(() => { const el=document.getElementById('thread-scroll'); return Boolean(el && el.scrollHeight > el.clientHeight + 300 && el.scrollHeight - el.scrollTop - el.clientHeight < 16); })()",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "cache alpha user scroll before switching away",
            "const el=document.getElementById('thread-scroll'); if (!el) throw new Error('missing conversation scroll'); el.scrollTop=0; el.dispatchEvent(new Event('scroll'));",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "scroll-to-bottom appears after a user scroll",
            "(() => { const button=document.querySelector('[data-testid=\"scroll-to-bottom\"]'); return Boolean(button && getComputedStyle(button).display !== 'none'); })()",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "rerender while scroll-to-bottom is visible",
            "document.querySelector('button[aria-label=\"Model\"]')?.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "scroll-to-bottom survives an unrelated Dioxus rerender",
            "(() => { const button=document.querySelector('[data-testid=\"scroll-to-bottom\"]'); return Boolean(button && getComputedStyle(button).display !== 'none'); })()",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "close rerender probe model menu",
            "document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));",
        )
        .await?;
        click_thread_row(&page, &harness.artifact_dir, "thread-beta-e2e").await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, "thread-beta-e2e", 10).await?;
        run_browser_script(
            &page,
            harness,
            "queue beta bottom scroll before restoring alpha",
            "window.cfuScrollToBottom();",
        )
        .await?;
        click_thread_row(&page, &harness.artifact_dir, ALPHA_THREAD_ID).await?;
        wait_for_selected_thread(&page, &harness.artifact_dir, ALPHA_THREAD_ID, 10).await?;
        sleep(Duration::from_millis(300)).await;
        assert_js_true(
            &page,
            harness,
            "thread restore ignores a stale delayed bottom scroll",
            "(() => { const el=document.getElementById('thread-scroll'); return Boolean(el && el.scrollTop < 16); })()",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "completed work uses a compact activity label",
            "(() => { const summary=document.querySelector('[data-testid=\"turn-work-activity\"] article > details > summary span.min-w-0.flex-1'); return summary?.textContent.trim() === 'Ran command'; })()",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "open compact completed terminal block",
            "const output=document.querySelector('[data-testid=\"command-output\"]'); const details=output?.closest('details'); if (!output || !details) throw new Error('missing terminal output'); details.querySelector('summary')?.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "completed terminal stays compact at six lines",
            "(() => { const output=document.querySelector('[data-testid=\"command-output\"]'); const lineHeight=parseFloat(getComputedStyle(output).lineHeight) || 20; return Boolean(output && output.dataset.fullOutput === 'false' && output.scrollHeight > output.clientHeight && output.clientHeight <= lineHeight * 6 + 16); })()",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "expand completed terminal block",
            "const button=document.querySelector('[data-testid=\"command-output-expand\"]'); if (!button) throw new Error('missing terminal expander'); button.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "expanded terminal exposes sixteen scrollable lines",
            "(() => { const output=document.querySelector('[data-testid=\"command-output\"]'); const lineHeight=parseFloat(getComputedStyle(output).lineHeight) || 20; return Boolean(output && output.dataset.fullOutput === 'true' && output.scrollHeight > output.clientHeight && output.clientHeight > lineHeight * 6 && output.clientHeight <= lineHeight * 16 + 16); })()",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "scroll expanded terminal block to its bottom",
            "const output=document.querySelector('[data-testid=\"command-output\"]'); if (!output) throw new Error('missing terminal output'); output.scrollTop=output.scrollHeight; output.dispatchEvent(new Event('scroll'));",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "expanded terminal accepts bottom scroll",
            "(() => { const output=document.querySelector('[data-testid=\"command-output\"]'); return Boolean(output && output.scrollTop + output.clientHeight >= output.scrollHeight - 2); })()",
        )
        .await?;
        run_browser_script(&page, harness, "manual scroll cancels queued bottom scroll",
            "const el=document.getElementById('thread-scroll'); if (!el) throw new Error('missing conversation scroll'); window.cfuScrollToBottom(); el.scrollTop=0; el.dispatchEvent(new Event('scroll')); ").await?;
        sleep(Duration::from_millis(300)).await;
        assert_js_true(&page, harness, "scroll-down button persists after a manual scroll",
            "(() => { const button=document.querySelector('[data-testid=\"scroll-to-bottom\"]'); return button && !button.hidden && getComputedStyle(button).display !== 'none' && button.getBoundingClientRect().height > 0; })()").await?;
        run_browser_script(&page, harness, "public scroll helpers stay callable after hydration",
            "if (typeof window.cfuScrollUserToTop !== 'function' || typeof window.cfuScrollToBottom !== 'function') throw new Error('missing public scroll helper'); window.cfuScrollUserToTop(); window.cfuScrollToBottom();").await?;
        wait_for_js_true(&page, harness, "public scroll helper reaches bottom and hides its control",
            "(() => { const el=document.getElementById('thread-scroll'); const button=document.querySelector('[data-testid=\"scroll-to-bottom\"]'); return Boolean(el && button && getComputedStyle(button).display === 'none' && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16); })()", 5).await?;
        run_browser_script(&page, harness, "scroll history away again for button click",
            "const el=document.getElementById('thread-scroll'); if (!el) throw new Error('missing conversation scroll'); el.scrollTop=0; el.dispatchEvent(new Event('scroll'));").await?;
        run_browser_script(&page, harness, "click scroll-down button",
            "const button=document.querySelector('[data-testid=\"scroll-to-bottom\"]'); if (!button || getComputedStyle(button).display === 'none') throw new Error('missing visible scroll-down button'); button.click();").await?;
        wait_for_js_true(&page, harness, "scroll-down button reaches bottom and hides",
            "(() => { const el=document.getElementById('thread-scroll'); const button=document.querySelector('[data-testid=\"scroll-to-bottom\"]'); return Boolean(el && button && getComputedStyle(button).display === 'none' && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16); })()", 5).await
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
    let result = async {
        check_live_submit_partial_before_final(&page, harness).await?;
        assert_js_true(&page, harness, "completed live turn remains at bottom",
            "(() => { const el=document.getElementById('thread-scroll'); return el && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16; })()").await
    }.await;
    close_case(browser, result, started, "live-partial-before-final case").await
}

pub(crate) async fn run_live_terminal_autoscroll(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;
    let result = async {
        run_browser_script(
            &page,
            harness,
            "record live terminal DOM mutations",
            "window.__cfuTerminalTrace=[]; const record=() => { const body=document.body.textContent || ''; const outputs=[...document.querySelectorAll('[data-testid=\"command-output\"]')].map((node) => { const style=getComputedStyle(node); return { text:node.textContent.slice(-160), lines:node.textContent.split('\\n').length, top:node.scrollTop, height:node.scrollHeight, client:node.clientHeight, rect:node.getBoundingClientRect().height, lineHeight:style.lineHeight, maxHeight:style.maxHeight, whiteSpace:style.whiteSpace, bound:Boolean(node.__cfuOutputBound) }; }); window.__cfuTerminalTrace.push({ time:Math.round(performance.now()), outputs, hasLatest:outputs.some((output) => output.text.includes('TERMINAL_AUTOSCROLL_LINE_19')), hasFinal:body.includes('TERMINAL_AUTOSCROLL_E2E_ASSISTANT_VISIBLE') }); if (window.__cfuTerminalTrace.length > 80) window.__cfuTerminalTrace.shift(); }; new MutationObserver(record).observe(document.documentElement, { childList:true, subtree:true, characterData:true, attributes:true }); record();",
        )
        .await?;
        submit_prompt_text(&page, "terminal autoscroll e2e prompt").await?;
        wait_for_js_true(
            &page,
            harness,
            "active terminal reaches the latest streamed line before completion",
            "(() => { const output=[...document.querySelectorAll('[data-testid=\"command-output\"]')].find((node) => node.textContent.includes('TERMINAL_AUTOSCROLL_LINE_19')); return Boolean(output && !document.body.textContent.includes('TERMINAL_AUTOSCROLL_E2E_ASSISTANT_VISIBLE')); })()",
            30,
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "active terminal is compact and follows streamed output to bottom",
            "(() => { const output=[...document.querySelectorAll('[data-testid=\"command-output\"]')].find((node) => node.textContent.includes('TERMINAL_AUTOSCROLL_LINE_19')); if (!output) return false; const lineHeight=parseFloat(getComputedStyle(output).lineHeight) || 20; return output.closest('details')?.open && output.dataset.fullOutput === 'false' && output.scrollHeight > output.clientHeight && output.clientHeight <= lineHeight * 6 + 16 && output.scrollTop + output.clientHeight >= output.scrollHeight - 2; })()",
            5,
        )
        .await?;
        wait_for_body_text(
            &page,
            &harness.artifact_dir,
            "TERMINAL_AUTOSCROLL_E2E_ASSISTANT_VISIBLE",
            30,
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "terminal turn completion keeps conversation at bottom",
            "(() => { const el=document.getElementById('thread-scroll'); return Boolean(el && el.scrollHeight - el.scrollTop - el.clientHeight < 16); })()",
        )
        .await
    }
    .await;
    close_case(browser, result, started, "live-terminal-autoscroll case").await
}

pub(crate) async fn run_file_change_diff_preview(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let (browser, page) = open_ready_page(harness).await?;
    let result = async {
        submit_prompt_text(&page, "file change diff e2e prompt").await?;
        wait_for_js_true(
            &page,
            harness,
            "live file change diff appears",
            "document.querySelector('[data-testid=\"file-change-diff-body\"]')",
            30,
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "active plain created diff is colored, counted, and compact",
            "(() => { \
                const body=document.querySelector('[data-testid=\"file-change-diff-body\"]'); \
                const block=body?.parentElement?.parentElement; \
                const additions=[...(block?.firstElementChild?.querySelectorAll('span') || [])] \
                    .map((node) => node.textContent.trim()) \
                    .find((text) => /^\\+\\d+$/.test(text)); \
                const line=[...(body ? body.children : [])].find((row) => row.classList.contains('border-[#42d98b]')); \
                if (!body || !additions || !line) return false; \
                const lineHeight=parseFloat(getComputedStyle(body).lineHeight) || 20; \
                return body.dataset.fullOutput === 'false' \
                    && body.scrollHeight > body.clientHeight \
                    && body.scrollTop + body.clientHeight >= body.scrollHeight - 2 \
                    && body.clientHeight <= lineHeight * 6 + 16 \
                    && Number(additions.slice(1)) > 0 \
                    && line.lastElementChild?.textContent.trim().startsWith('+'); \
            })()",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "file diff cards keep a visual gap",
            "(() => { \
                const bodies=[...document.querySelectorAll('[data-testid=\"file-change-diff-body\"]')]; \
                const cards=bodies.map((body) => body.parentElement?.parentElement); \
                if (cards.length !== 2 || cards.some((card) => !card)) return false; \
                const [first, second]=cards.map((card) => card.getBoundingClientRect()); \
                return second.top - first.bottom >= 7; \
            })()",
        )
        .await?;
        wait_for_body_text(
            &page,
            &harness.artifact_dir,
            "FILE_CHANGE_DIFF_E2E_ASSISTANT_VISIBLE",
            30,
        )
        .await?;
        wait_for_js_true(
            &page,
            harness,
            "completed file change collapses",
            "(() => { const details=document.querySelector('[data-testid=\"file-change-diff-body\"]')?.closest('details'); return Boolean(details && !details.open); })()",
            30,
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "open completed file change",
            "const details=document.querySelector('[data-testid=\"file-change-diff-body\"]')?.closest('details'); if (!details) throw new Error('missing completed file change'); details.querySelector('summary')?.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "completed diff stays at six lines until expanded",
            "(() => { const body=document.querySelector('[data-testid=\"file-change-diff-body\"]'); return Boolean(body && body.scrollHeight > body.clientHeight && getComputedStyle(body).overflowY === 'auto'); })()",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "expand completed file change",
            "const button=document.querySelector('[data-testid=\"file-change-diff-expand\"]'); if (!button) throw new Error('missing file diff expander'); button.click();",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "expanded diff exposes sixteen scrollable lines",
            "(() => { \
                const body=document.querySelector('[data-testid=\"file-change-diff-body\"]'); \
                if (!body) return false; \
                const lineHeight=parseFloat(getComputedStyle(body).lineHeight) || 20; \
                return body.scrollHeight > body.clientHeight \
                    && body.clientHeight > lineHeight * 6 \
                    && body.clientHeight <= lineHeight * 16 + 16 \
                    && getComputedStyle(body).overflowY === 'auto'; \
            })()",
        )
        .await?;
        run_browser_script(
            &page,
            harness,
            "scroll expanded diff to its bottom",
            "const body=document.querySelector('[data-testid=\"file-change-diff-body\"]'); if (!body) throw new Error('missing diff body'); body.scrollTop=body.scrollHeight; body.dispatchEvent(new Event('scroll'));",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "expanded diff accepts bottom scroll",
            "(() => { const body=document.querySelector('[data-testid=\"file-change-diff-body\"]'); return Boolean(body && body.scrollTop + body.clientHeight >= body.scrollHeight - 2); })()",
        )
        .await
    }
    .await;
    close_case(browser, result, started, "file-change-diff-preview case").await
}

pub(crate) async fn run_visual_baselines(harness: &Harness) -> TestResult<()> {
    let started = Instant::now();
    let snapshot_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("screenshots");

    for (index, case_name) in VISUAL_CASES.into_iter().enumerate() {
        let isolated_harness = if index == 0 {
            None
        } else {
            Some(Harness::start(&format!(
                "chromiumoxide-visual-{case_name}"
            ))?)
        };
        let case_harness = isolated_harness.as_ref().unwrap_or(harness);
        seed_visual_case(case_harness, case_name).await?;
        for (viewport_name, width, height, mobile) in VISUAL_VIEWPORTS {
            capture_visual_case(
                case_harness,
                &snapshot_root,
                case_name,
                viewport_name,
                width,
                height,
                mobile,
            )
            .await?;
        }
    }
    normalize_visual_snapshots(&snapshot_root)?;

    eprintln!(
        "[chromiumoxide] visual baselines {:.2}s",
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

const VISUAL_CASES: [&str; 11] = [
    "composer-sidebar",
    "attachments",
    "existing-thread",
    "new-chat",
    "thread-autoscroll",
    "switch-during-generation",
    "live-partial",
    "terminal-autoscroll",
    "file-change-preview",
    "mobile-navigation",
    "project-drag-targets",
];

const VISUAL_VIEWPORTS: [(&str, u32, u32, bool); 3] = [
    ("desktop", 1440, 900, false),
    ("tablet", 834, 1112, false),
    ("mobile", 390, 844, true),
];

async fn seed_visual_case(harness: &Harness, case_name: &str) -> TestResult<()> {
    match case_name {
        "composer-sidebar" => run_composer_and_sidebar_controls(harness).await,
        "attachments" => run_composer_attachments_upload_and_drop(harness).await,
        "existing-thread" => run_existing_thread_submit(harness).await,
        "new-chat" => run_new_chat_submit_and_append(harness).await,
        "thread-autoscroll" => run_thread_switching_and_autoscroll(harness).await,
        "switch-during-generation" => run_switch_during_generation(harness).await,
        "live-partial" => run_live_partial_before_final(harness).await,
        "terminal-autoscroll" => run_live_terminal_autoscroll(harness).await,
        "file-change-preview" => run_file_change_diff_preview(harness).await,
        "mobile-navigation" => run_mobile_navigation_and_thread_actions(harness).await,
        "project-drag-targets" => run_thread_project_drag_targets(harness).await,
        _ => Err(format!("unknown visual case: {case_name}").into()),
    }
}

async fn capture_visual_case(
    harness: &Harness,
    snapshot_root: &std::path::Path,
    case_name: &str,
    viewport_name: &str,
    width: u32,
    height: u32,
    mobile: bool,
) -> TestResult<()> {
    let (mut browser, page) = open_browser_with_viewport(harness, width, height, mobile).await?;
    let result = async {
        wait_for_visual_page(&page, harness).await?;
        run_browser_script(
            &page,
            harness,
            "freeze visual motion",
            "const id='cfu-visual-freeze-motion'; let style=document.getElementById(id); if (!style) { style=document.createElement('style'); style.id=id; style.textContent='*,*::before,*::after{animation:none!important;transition:none!important;caret-color:transparent!important}[data-testid=\"sidebar-thread-select\"]>[data-testid=\"sidebar-thread-relative-time\"],[data-testid=\"sidebar-thread-select\"]>.cfu-delayed-spinner{visibility:hidden!important;width:2rem!important;height:.75rem!important;border-color:transparent!important}'; document.head.append(style); } document.documentElement.dataset.cfuVisualCapture='true';",
        )
        .await?;
        assert_js_true(
            &page,
            harness,
            "visual motion freeze disables spinner animation",
            "(() => { const probe=document.createElement('div'); probe.className='animate-spin'; document.body.append(probe); const frozen=getComputedStyle(probe).animationName === 'none'; probe.remove(); return frozen; })()",
        )
        .await?;
        prepare_visual_case(&page, harness, case_name, mobile).await?;
        assert_js_true(
            &page,
            harness,
            &format!("{case_name} {viewport_name} has no browser errors"),
            "true",
        )
        .await?;
        write_visual_snapshot(
            &page,
            &snapshot_root.join(format!("{case_name}-{viewport_name}.png")),
        )
        .await
    }
    .await;
    let _ = browser.close().await;
    let _ = browser.wait().await;
    result
}

async fn wait_for_visual_page(page: &Page, harness: &Harness) -> TestResult<()> {
    wait_for_body_text(page, &harness.artifact_dir, "Alpha long scroll", 120).await?;
    wait_for_js_true(
        page,
        harness,
        "visual sidebar background loads before capture",
        "(() => { const image=document.querySelector('[data-testid=\"sidebar\"] img[src*=\"sidebar-smoked-glass-bg\"]'); return Boolean(image?.complete && image.naturalWidth > 0); })()",
        30,
    )
    .await?;
    wait_for_js_true(
        page,
        harness,
        "visual page beta thread mounts",
        "!!document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"thread-beta-e2e\"]')",
        120,
    )
    .await?;
    assert_js_true(
        page,
        harness,
        "visual page composer mounts",
        "document.querySelector('[data-testid=\"composer-prompt\"]')",
    )
    .await
}

async fn prepare_visual_case(
    page: &Page,
    harness: &Harness,
    case_name: &str,
    mobile: bool,
) -> TestResult<()> {
    match case_name {
        "composer-sidebar" => Ok(()),
        "attachments" => {
            wait_for_body_text(
                page,
                &harness.artifact_dir,
                "LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE",
                30,
            )
            .await
        }
        "existing-thread" => {
            click_thread_row(page, &harness.artifact_dir, "thread-beta-e2e").await?;
            wait_for_body_text(
                page,
                &harness.artifact_dir,
                "EXISTING_THREAD_PROMPT_VISIBLE",
                30,
            )
            .await
        }
        "new-chat" => {
            click_thread_row(page, &harness.artifact_dir, "thread-new-e2e").await?;
            wait_for_body_text(
                page,
                &harness.artifact_dir,
                "NEW_CHAT_SECOND_APPEND_VISIBLE",
                30,
            )
            .await
        }
        "thread-autoscroll" => {
            eval_void(
                page,
                "const el=document.getElementById('thread-scroll'); if (el) el.scrollTop=el.scrollHeight; true;",
            )
            .await
        }
        "switch-during-generation" => {
            wait_for_body_text(
                page,
                &harness.artifact_dir,
                "SWITCH_DURING_GENERATION_VISIBLE",
                30,
            )
            .await
        }
        "live-partial" => {
            wait_for_body_text(
                page,
                &harness.artifact_dir,
                "LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE",
                30,
            )
            .await
        }
        "terminal-autoscroll" => {
            wait_for_body_text(
                page,
                &harness.artifact_dir,
                "TERMINAL_AUTOSCROLL_E2E_ASSISTANT_VISIBLE",
                30,
            )
            .await?;
            run_browser_script(
                page,
                harness,
                "open visual terminal",
                "const output=document.querySelector('[data-testid=\"command-output\"]'); const terminal=output?.closest('details'); const work=terminal?.parentElement?.closest('details'); if (!terminal) throw new Error('missing visual terminal'); if (work && !work.open) work.querySelector(':scope > summary')?.click(); if (!terminal.open) terminal.querySelector(':scope > summary')?.click();",
            )
            .await
        }
        "file-change-preview" => {
            wait_for_body_text(
                page,
                &harness.artifact_dir,
                "FILE_CHANGE_DIFF_E2E_ASSISTANT_VISIBLE",
                30,
            )
            .await?;
            run_browser_script(
                page,
                harness,
                "open visual diffs",
                "const bodies=[...document.querySelectorAll('[data-testid=\"file-change-diff-body\"]')]; const first=bodies[0]; const file=first?.closest('details'); const work=file?.parentElement?.closest('details'); if (!first || !file) throw new Error('missing visual diff'); if (work && !work.open) work.querySelector(':scope > summary')?.click(); for (const body of bodies) { const details=body.closest('details'); if (details && !details.open) details.querySelector(':scope > summary')?.click(); }",
            )
            .await
        }
        "mobile-navigation" => {
            click_thread_row(page, &harness.artifact_dir, "thread-beta-e2e").await?;
            wait_for_selected_thread(page, &harness.artifact_dir, "thread-beta-e2e", 30).await?;
            wait_for_body_text(page, &harness.artifact_dir, "BETA_THREAD_VISIBLE", 30).await?;
            if mobile {
                run_browser_script(
                    page,
                    harness,
                    "open visual mobile drawer",
                    "document.querySelector('[data-testid=\"mobile-sidebar-toggle\"]')?.click();",
                )
                .await?;
            }
            Ok(())
        }
        "project-drag-targets" => {
            if mobile {
                run_browser_script(
                    page,
                    harness,
                    "open visual project drawer",
                    "document.querySelector('[data-testid=\"mobile-sidebar-toggle\"]')?.click();",
                )
                .await?;
            }
            drag_thread_start(page, harness, "thread-alpha-e2e").await?;
            run_browser_script(
                page,
                harness,
                "show visual project drag target",
                "const target=document.querySelector('[data-project-cwd=\"/workspace/jisp\"]'); if (!target) throw new Error('missing visual project target'); target.dispatchEvent(new DragEvent('dragover', { bubbles:true, cancelable:true, dataTransfer:new DataTransfer() }));",
            )
            .await
        }
        _ => Err(format!("unknown visual case: {case_name}").into()),
    }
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
