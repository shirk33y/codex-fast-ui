use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};

use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::fetcher::{BrowserFetcher, BrowserFetcherOptions};
use chromiumoxide::handler::viewport::Viewport;
use chromiumoxide::Page;
use futures_util::StreamExt;
use tokio::time::{sleep, timeout};

pub type TestResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub(crate) const ALPHA_THREAD_ID: &str = "thread-alpha-e2e";
const PROMPT: &str = "live submit e2e prompt";
const PARTIAL: &str = "LIVE_SUBMIT";
const FINAL: &str = "LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE";
static BROWSER_PROFILE_ID: AtomicUsize = AtomicUsize::new(0);

pub struct Harness {
    pub(crate) artifact_dir: PathBuf,
    browser_profile_dir: PathBuf,
    fake_log: PathBuf,
    ui_port: u16,
    fake_server: Child,
    ui_server: Child,
}

impl Harness {
    pub fn start(case_name: &str) -> TestResult<Self> {
        let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let run_id = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or_default();
        let artifact_dir = repo_root
            .join(".agents")
            .join("artifacts")
            .join("0153-chromiumoxide-live-submit-rust-test")
            .join(format!("{case_name}-{run_id}"));
        let browser_profile_dir = repo_root
            .join("target")
            .join("dx-test")
            .join("chromiumoxide-profiles")
            .join(format!("{case_name}-{run_id}"));
        let fake_log = artifact_dir.join("fake-app-server.log");
        let ui_log = artifact_dir.join("dioxus-server.log");
        let bundle_dir = resolve_bundle_dir(&repo_root)?;
        let server_bin = bundle_dir.join("server");
        let public_dir = bundle_dir.join("public");

        fs::create_dir_all(&artifact_dir)?;
        fs::create_dir_all(&browser_profile_dir)?;
        File::create(&fake_log)?;
        File::create(&ui_log)?;

        let ui_port = pick_free_port(10210, None)?;
        let app_server_port = pick_free_port(10211, Some(ui_port))?;
        log_line(
            &artifact_dir,
            &format!("ports ui={ui_port} app={app_server_port}"),
        );

        let fake_server = Command::new("scripts/e2e/fake-live-submit-app-server.py")
            .current_dir(&repo_root)
            .arg("127.0.0.1")
            .arg(app_server_port.to_string())
            .stdout(Stdio::from(File::create(&fake_log)?))
            .stderr(Stdio::from(File::options().append(true).open(&fake_log)?))
            .spawn()?;

        let ui_server = Command::new("setsid")
            .current_dir(&bundle_dir)
            .arg(&server_bin)
            .env(
                "CODEX_APP_SERVER_WS",
                format!("ws://127.0.0.1:{app_server_port}"),
            )
            .env("IP", "127.0.0.1")
            .env("PORT", ui_port.to_string())
            .env("DIOXUS_PUBLIC_PATH", &public_dir)
            .env("CODEX_FAST_UI_E2E_LOG", "trace")
            .env(
                "RUST_LOG",
                env::var("CODEX_FAST_UI_E2E_RUST_LOG").unwrap_or_else(|_| {
                    "warn,codex_fast_ui=debug,tungstenite=debug,tokio_tungstenite=debug".to_string()
                }),
            )
            .stdout(Stdio::from(File::create(&ui_log)?))
            .stderr(Stdio::from(File::options().append(true).open(&ui_log)?))
            .spawn()?;

        let harness = Self {
            artifact_dir,
            browser_profile_dir,
            fake_log,
            ui_port,
            fake_server,
            ui_server,
        };
        harness.wait_for_ui()?;
        log_line(&harness.artifact_dir, "ui ready");
        Ok(harness)
    }

    pub(crate) fn ui_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.ui_port)
    }

    pub fn wait_for_ui(&self) -> TestResult<()> {
        let deadline = Instant::now() + Duration::from_secs(60);
        let addr = format!("127.0.0.1:{}", self.ui_port);
        while Instant::now() < deadline {
            if self.fake_server_has_exited()? {
                return Err(test_error("fake app-server exited before UI became ready"));
            }
            if self.ui_server_has_exited()? {
                return Err(test_error("Dioxus server exited before UI became ready"));
            }
            if http_get_root(&addr).is_ok() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        Err(test_error("timed out waiting for Dioxus test UI"))
    }

    fn fake_server_has_exited(&self) -> TestResult<bool> {
        process_exited(&self.fake_server)
    }

    fn ui_server_has_exited(&self) -> TestResult<bool> {
        process_exited(&self.ui_server)
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        kill_process_group(self.ui_server.id());
        let _ = self.ui_server.wait();
        let _ = self.fake_server.kill();
        let _ = self.fake_server.wait();
        let _ = fs::remove_dir_all(&self.browser_profile_dir);
    }
}

// --- Browser launch and page open ---

pub(crate) async fn open_browser(harness: &Harness) -> TestResult<(Browser, Page)> {
    open_browser_with_viewport(harness, 1280, 800, false).await
}

pub(crate) async fn open_mobile_browser(harness: &Harness) -> TestResult<(Browser, Page)> {
    open_browser_with_viewport(harness, 390, 844, true).await
}

pub(crate) async fn open_browser_with_viewport(
    harness: &Harness,
    width: u32,
    height: u32,
    mobile: bool,
) -> TestResult<(Browser, Page)> {
    let chrome = chrome_executable(&harness.artifact_dir).await?;
    let profile_id = BROWSER_PROFILE_ID.fetch_add(1, Ordering::Relaxed);
    log_line(&harness.artifact_dir, "launching browser");
    let (browser, mut handler) = Browser::launch(
        BrowserConfig::builder()
            .chrome_executable(chrome)
            .no_sandbox()
            .window_size(width, height)
            .viewport(Viewport {
                width,
                height,
                device_scale_factor: Some(1.0),
                emulating_mobile: mobile,
                is_landscape: !mobile,
                has_touch: mobile,
            })
            .request_timeout(Duration::from_secs(30))
            .launch_timeout(Duration::from_secs(30))
            // A closed Chromium process can briefly retain its profile lock.
            // Tests communicate through the fake app-server, not browser storage.
            .user_data_dir(
                harness
                    .browser_profile_dir
                    .join(format!("chrome-profile-{profile_id}")),
            )
            .build()
            .map_err(test_error)?,
    )
    .await?;
    log_line(&harness.artifact_dir, "browser launched");

    // Drain CDP events unconditionally. Breaking on errors kills the
    // message pump and hangs every subsequent page op.
    let handler_task = tokio::spawn(async move {
        while let Some(event) = handler.next().await {
            let _ = event;
        }
    });

    // new_page with a real URL can hang on WASM-heavy pages (chromiumoxide
    // awaits a lifecycle event that may not fire). Open about:blank first.
    log_line(&harness.artifact_dir, "opening page");
    let page = browser.new_page("about:blank").await?;
    log_line(&harness.artifact_dir, "blank page opened, navigating");
    page.goto(format!("http://127.0.0.1:{}/", harness.ui_port))
        .await?;
    log_line(&harness.artifact_dir, "navigated, waiting for mount");
    sleep(Duration::from_secs(3)).await;
    std::mem::forget(handler_task);
    Ok((browser, page))
}

pub(crate) async fn wait_for_initial_content(page: &Page, harness: &Harness) -> TestResult<()> {
    wait_for_body_text(page, &harness.artifact_dir, "Alpha long scroll", 120).await?;
    wait_for_body_text(page, &harness.artifact_dir, "Beta prompt target", 120).await?;
    wait_for_body_text(
        page,
        &harness.artifact_dir,
        "Alpha history assistant line 33",
        120,
    )
    .await?;
    assert_browser_bootstrap(page, harness).await?;
    assert_no_browser_errors(page, harness, "initial content").await?;
    log_line(&harness.artifact_dir, "initial content ready");
    Ok(())
}

// --- Interaction helpers ---

pub(crate) async fn click_thread_row(
    page: &Page,
    artifact_dir: &Path,
    thread_id: &str,
) -> TestResult<()> {
    let selector = format!(
        "[data-testid=\"sidebar-thread-row\"][data-thread-id=\"{thread_id}\"] [data-testid=\"sidebar-thread-select\"]"
    );
    let selector_json = serde_json::to_string(&selector)?;
    let script = format!(
        "() => {{ const el = document.querySelector({selector_json}); if (!el) throw new Error('thread row not found: {thread_id}'); el.click(); return true; }}"
    );
    match timeout(Duration::from_secs(5), page.evaluate_function(script)).await {
        Ok(Ok(result)) => {
            let ok: bool = result.into_value().unwrap_or(false);
            if !ok {
                fail_with_artifacts(
                    page,
                    artifact_dir,
                    &format!("failed to click thread row {thread_id}"),
                )
                .await?;
            }
        }
        Ok(Err(e)) => {
            fail_with_artifacts(
                page,
                artifact_dir,
                &format!("failed to click thread row {thread_id}: {e}"),
            )
            .await?;
        }
        Err(_) => {
            fail_with_artifacts(
                page,
                artifact_dir,
                &format!("timed out clicking thread row {thread_id}"),
            )
            .await?;
        }
    }
    Ok(())
}

pub(crate) async fn submit_prompt_text(page: &Page, prompt: &str) -> TestResult<()> {
    let prompt_json = serde_json::to_string(prompt)?;
    let script = format!(
        "() => {{ \
           const el = document.querySelector('[data-testid=\"composer-prompt\"]'); \
           if (!el) throw new Error('composer not found'); \
           el.focus(); \
           el.value = {prompt_json}; \
           el.dispatchEvent(new Event('input', {{ bubbles: true }})); \
           return true; \
         }}"
    );
    let result = timeout(Duration::from_secs(10), page.evaluate_function(script))
        .await
        .map_err(|_| test_error("timed out submitting prompt"))??;
    let ok: bool = result.into_value().unwrap_or(false);
    if !ok {
        return Err(test_error("submit_prompt_text returned false"));
    }
    sleep(Duration::from_millis(250)).await;
    let click_script = "() => { const button = document.querySelector('[data-testid=\"composer-send-button\"]'); if (!button) throw new Error('missing send button'); button.click(); return true; }";
    let _: bool = timeout(Duration::from_secs(5), page.evaluate_function(click_script))
        .await
        .map_err(|_| test_error("timed out clicking send button"))??
        .into_value()
        .unwrap_or(false);
    Ok(())
}

pub(crate) async fn assert_js_true(
    page: &Page,
    harness: &Harness,
    label: &str,
    expression: &str,
) -> TestResult<()> {
    assert_no_browser_errors(page, harness, label).await?;
    let script = format!("() => Boolean({expression})");
    let result: bool = timeout(Duration::from_secs(5), page.evaluate_function(script))
        .await
        .map_err(|_| test_error("timed out in assertion"))?
        .map_or(false, |r| r.into_value().unwrap_or(false));
    if result {
        Ok(())
    } else {
        fail_with_artifacts(
            page,
            &harness.artifact_dir,
            &format!("assertion failed: {label}"),
        )
        .await
    }
}

pub(crate) async fn assert_no_browser_errors(
    page: &Page,
    harness: &Harness,
    label: &str,
) -> TestResult<()> {
    let raw: String = timeout(
        Duration::from_secs(5),
        page.evaluate_function(
            "() => JSON.stringify(window.__cfuJsErrors || [{ kind: 'bootstrap', message: 'missing browser error collector' }])",
        ),
    )
    .await
    .map_err(|_| test_error("timed out reading browser errors"))??
    .into_value()?;
    let errors: Vec<serde_json::Value> = serde_json::from_str(&raw)?;
    if errors.is_empty() {
        return Ok(());
    }
    fail_with_artifacts(
        page,
        &harness.artifact_dir,
        &format!("browser errors before {label}: {errors:?}"),
    )
    .await
}

async fn assert_browser_bootstrap(page: &Page, harness: &Harness) -> TestResult<()> {
    let raw: String = timeout(
        Duration::from_secs(5),
        page.evaluate_function(
            r#"async () => {
                const expected = {
                    'tailwind.generated.css': '/tailwind.generated.css',
                    'js-errors.js': '/js-errors.js',
                    'autoscroll.js': '/autoscroll.js',
                    'file-drag-overlay.js': '/file-drag-overlay.js',
                };
                const nodes = [...document.querySelectorAll('link[rel="stylesheet"][href], script[src]')];
                const assets = await Promise.all(nodes.map(async (node) => {
                    const attr = node.tagName === 'LINK' ? 'href' : 'src';
                    const raw = node.getAttribute(attr) || '';
                    const name = raw.split('/').pop();
                    if (!(name in expected)) return null;
                    const response = await fetch(node[attr], { cache: 'no-store' });
                    const body = await response.text();
                    return {
                        name,
                        raw,
                        status: response.status,
                        contentType: response.headers.get('content-type') || '',
                        isHtml: body.trimStart().startsWith('<'),
                    };
                }));
                return JSON.stringify({
                    path: location.pathname,
                    assets: assets.filter(Boolean),
                    helpers: {
                        errors: Array.isArray(window.__cfuJsErrors),
                        autoscroll: typeof window.cfuScrollToBottom === 'function' && window.__cfuAutoScrollBound === true,
                        fileDrag: window.__cfuFileDragOverlayInstalled === true,
                    },
                });
            }"#,
        ),
    )
    .await
    .map_err(|_| test_error("timed out validating browser bootstrap assets"))??
    .into_value()?;
    let snapshot: serde_json::Value = serde_json::from_str(&raw)?;
    let assets = snapshot["assets"]
        .as_array()
        .ok_or_else(|| test_error("browser bootstrap validation did not return an asset list"))?;
    let mut problems = Vec::new();
    if !snapshot["path"]
        .as_str()
        .is_some_and(|path| path.starts_with("/c/"))
    {
        problems.push(format!(
            "expected nested conversation route: {}",
            snapshot["path"]
        ));
    }
    for (name, path, is_script) in [
        ("tailwind.generated.css", "/tailwind.generated.css", false),
        ("js-errors.js", "/js-errors.js", true),
        ("autoscroll.js", "/autoscroll.js", true),
        ("file-drag-overlay.js", "/file-drag-overlay.js", true),
    ] {
        let matches: Vec<_> = assets
            .iter()
            .filter(|asset| asset["name"].as_str() == Some(name))
            .collect();
        if matches.len() != 1 {
            problems.push(format!("{name}: expected one tag, got {}", matches.len()));
            continue;
        }
        let asset = matches[0];
        let content_type = asset["contentType"].as_str().unwrap_or_default();
        let correct_type = if is_script {
            content_type.contains("javascript")
        } else {
            content_type.starts_with("text/css")
        };
        if asset["raw"].as_str() != Some(path)
            || asset["status"].as_u64() != Some(200)
            || !correct_type
            || asset["isHtml"].as_bool() != Some(false)
        {
            problems.push(format!("{name}: {asset}"));
        }
    }
    let helpers = &snapshot["helpers"];
    if helpers["errors"].as_bool() != Some(true)
        || helpers["autoscroll"].as_bool() != Some(true)
        || helpers["fileDrag"].as_bool() != Some(true)
    {
        problems.push(format!("helpers: {helpers}"));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        fail_with_artifacts(
            page,
            &harness.artifact_dir,
            &format!("browser bootstrap invalid: {}", problems.join("; ")),
        )
        .await
    }
}

pub(crate) async fn eval_void(page: &Page, expression: &str) -> TestResult<()> {
    let script = format!("() => {{ {expression}; }}");
    let _ = timeout(Duration::from_secs(5), page.evaluate_function(script))
        .await
        .map_err(|_| test_error("timed out in eval_void"))??;
    Ok(())
}

pub(crate) async fn run_browser_script(
    page: &Page,
    harness: &Harness,
    label: &str,
    script: &str,
) -> TestResult<()> {
    let wrapped = format!("() => {{ {script}; return true; }}");
    match timeout(Duration::from_secs(5), page.evaluate_function(wrapped)).await {
        Ok(Ok(result)) => {
            let ok: bool = result.into_value().unwrap_or(false);
            if !ok {
                fail_with_artifacts(
                    page,
                    &harness.artifact_dir,
                    &format!("browser script failed: {label}"),
                )
                .await?;
            }
        }
        Ok(Err(e)) => {
            fail_with_artifacts(
                page,
                &harness.artifact_dir,
                &format!("browser script failed: {label}: {e}"),
            )
            .await?;
        }
        Err(_) => {
            fail_with_artifacts(
                page,
                &harness.artifact_dir,
                &format!("browser script timed out: {label}"),
            )
            .await?;
        }
    }
    Ok(())
}

// --- Waiting helpers ---

pub(crate) async fn wait_for_body_text(
    page: &Page,
    artifact_dir: &Path,
    expected: &str,
    timeout_secs: u64,
) -> TestResult<()> {
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    loop {
        let text = body_text(page).await.unwrap_or_default();
        if text.contains(expected) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            fail_with_artifacts(
                page,
                artifact_dir,
                &format!("timed out waiting for body text: {expected}"),
            )
            .await?;
        }
        sleep(Duration::from_millis(250)).await;
    }
}

pub(crate) async fn wait_until_body_not_contains(
    page: &Page,
    artifact_dir: &Path,
    unexpected: &str,
    timeout_secs: u64,
) -> TestResult<()> {
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    loop {
        let text = body_text(page).await.unwrap_or_default();
        if !text.contains(unexpected) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            fail_with_artifacts(
                page,
                artifact_dir,
                &format!("timed out waiting for body text to disappear: {unexpected}"),
            )
            .await?;
        }
        sleep(Duration::from_millis(250)).await;
    }
}

pub(crate) async fn wait_for_selected_thread(
    page: &Page,
    artifact_dir: &Path,
    thread_id: &str,
    timeout_secs: u64,
) -> TestResult<()> {
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    loop {
        let selected: String = timeout(
            Duration::from_secs(5),
            page.evaluate_function(
                "() => document.querySelector('[data-testid=\"conversation-scroll\"]')?.getAttribute('data-thread-id') || ''",
            ),
        )
        .await
        .ok()
        .and_then(|r| r.ok())
        .and_then(|r| r.into_value().ok())
        .unwrap_or_default();
        if selected == thread_id {
            return Ok(());
        }
        if Instant::now() >= deadline {
            fail_with_artifacts(
                page,
                artifact_dir,
                &format!("timed out waiting for selected thread: {thread_id}"),
            )
            .await?;
        }
        sleep(Duration::from_millis(250)).await;
    }
}

// --- Complex flow helpers ---

pub(crate) async fn check_live_submit_partial_before_final(
    page: &Page,
    harness: &Harness,
) -> TestResult<()> {
    let reads_before = count_alpha_thread_reads(&harness.fake_log)?;
    start_partial_before_final_watch(page).await?;
    submit_prompt_text(page, PROMPT).await?;
    capture_snapshot(page, &harness.artifact_dir, "03-after-submit").await;
    if wait_for_partial_before_final_or_final(page, 30).await? {
        capture_snapshot(page, &harness.artifact_dir, "04-partial-before-final").await;
        assert_js_true(
            page,
            harness,
            "partial live content keeps the conversation at bottom",
            "(() => { const el=document.getElementById('thread-scroll'); return el && (el.scrollHeight - el.scrollTop - el.clientHeight) < 16; })()",
        )
        .await?;
    }
    wait_for_body_text(page, &harness.artifact_dir, FINAL, 30).await?;
    capture_snapshot(page, &harness.artifact_dir, "05-final-visible").await;

    let partial_seen: bool = timeout(
        Duration::from_secs(5),
        page.evaluate_function("() => window.__codexFastUiPartialBeforeFinalSeen === true"),
    )
    .await
    .map_err(|_| test_error("timed out checking partial seen"))??
    .into_value()
    .unwrap_or(false);

    if !partial_seen {
        fail_with_artifacts(
            page,
            &harness.artifact_dir,
            "live submit partial was not visible before final",
        )
        .await?;
    }

    sleep(Duration::from_millis(1500)).await;
    let reads_after = count_alpha_thread_reads(&harness.fake_log)?;
    let delta = reads_after.saturating_sub(reads_before);
    if delta > 5 {
        fail_with_artifacts(
            page,
            &harness.artifact_dir,
            &format!("thread/read polling delta too high: got {delta}, expected <= 5"),
        )
        .await?;
    }
    Ok(())
}

pub(crate) async fn check_searchable_select(
    page: &Page,
    harness: &Harness,
    label: &str,
) -> TestResult<()> {
    open_select_with_keyboard(page, harness, label).await?;
    wait_for_select_search_popup(page, harness, label).await?;
    if label == "Model" {
        assert_js_true(
            page,
            harness,
            "Model recent options render above separator",
            "(() => { \
                const recent = [...document.querySelectorAll('[data-testid=\"composer-select-recent-option\"]')]; \
                const separator = document.querySelector('[data-testid=\"composer-select-recent-separator\"]'); \
                const normal = document.querySelector('[data-testid=\"composer-select-option\"]'); \
                if (recent.length !== 4 || !separator || !normal) return false; \
                const labels = recent.map((button) => button.textContent.trim()); \
                const expected = ['E2E Long', 'E2E Coder', 'E2E Reasoner', 'E2E Mini']; \
                if (labels.some((label, index) => label !== expected[index])) return false; \
                const recentTop = recent[0].getBoundingClientRect().top; \
                const separatorTop = separator.getBoundingClientRect().top; \
                const normalTop = normal.getBoundingClientRect().top; \
                return recentTop < separatorTop && separatorTop < normalTop; \
            })()",
        )
        .await?;
    }
    assert_js_true(
        page,
        harness,
        &format!("{label} search keeps text cursor and options use normal cursor"),
        "(() => { const input = document.querySelector('[data-testid=\"composer-select-search\"]'); if (!input || getComputedStyle(input).cursor !== 'text') return false; const option = document.querySelector('[data-testid=\"composer-select-option\"]'); return Boolean(option && getComputedStyle(option).cursor !== 'pointer'); })()",
    )
    .await?;
    let script = "(() => { const input = document.querySelector('[data-testid=\"composer-select-search\"]'); if (!input) throw new Error('no search input'); input.focus(); input.value = 'definitely-no-match-value'; input.dispatchEvent(new Event('input', { bubbles: true })); return true; })()";
    run_browser_script(page, harness, "search filter type", script).await?;
    sleep(Duration::from_millis(250)).await;
    assert_js_true(
        page,
        harness,
        &format!("{label} search filters"),
        "document.querySelector('[data-testid=\"composer-select-no-results\"]')",
    )
    .await?;
    if label == "Model" {
        assert_js_true(
            page,
            harness,
            "Model search hides recent options",
            "!document.querySelector('[data-testid=\"composer-select-recent-option\"]') \
                && !document.querySelector('[data-testid=\"composer-select-recent-separator\"]')",
        )
        .await?;
    }
    close_select_with_escape(page, harness, label).await?;
    run_browser_script(
        page,
        harness,
        &format!("{label} open for outside click"),
        &format!("const trigger = document.querySelector('button[aria-label=\"{label}\"]'); if (!trigger) throw new Error('missing {label} trigger'); trigger.click();"),
    )
    .await?;
    sleep(Duration::from_millis(250)).await;
    assert_js_true(
        page,
        harness,
        &format!("{label} reopened for outside click"),
        "document.querySelector('[data-testid=\"composer-popup-select\"]')",
    )
    .await?;
    run_browser_script(page, harness, "outside click close", "const target = document.querySelector('header'); if (!target) throw new Error('missing header'); target.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, composed: true }));").await?;
    sleep(Duration::from_millis(500)).await;
    assert_js_true(
        page,
        harness,
        &format!("{label} outside click closed"),
        "!document.querySelector('[data-testid=\"composer-popup-select\"]')",
    )
    .await
}

pub(crate) async fn remember_models_for_recent_select(
    page: &Page,
    harness: &Harness,
) -> TestResult<()> {
    for label in ["E2E Mini", "E2E Reasoner", "E2E Coder", "E2E Long"] {
        open_select_with_keyboard(page, harness, "Model").await?;
        let label_json = serde_json::to_string(label)?;
        let script = format!(
            "const label = {label_json}; \
            const options = [...document.querySelectorAll('[data-testid=\"composer-select-option\"]')]; \
            const option = options.find((button) => button.textContent.trim() === label); \
            if (!option) throw new Error('missing model option: ' + label); \
            option.click();"
        );
        run_browser_script(page, harness, &format!("select {label} model"), &script).await?;
        sleep(Duration::from_millis(150)).await;
    }
    Ok(())
}

pub(crate) async fn check_plain_select(
    page: &Page,
    harness: &Harness,
    label: &str,
) -> TestResult<()> {
    open_select_with_keyboard(page, harness, label).await?;
    assert_js_true(
        page,
        harness,
        &format!("{label} option uses normal cursor"),
        "(() => { const option = document.querySelector('[data-testid=\"composer-select-option\"]'); return Boolean(option && getComputedStyle(option).cursor !== 'pointer'); })()",
    )
    .await?;
    close_select_with_escape(page, harness, label).await?;
    run_browser_script(
        page,
        harness,
        &format!("{label} open for outside click"),
        &format!("const trigger = document.querySelector('button[aria-label=\"{label}\"]'); if (!trigger) throw new Error('missing {label} trigger'); trigger.click();"),
    )
    .await?;
    sleep(Duration::from_millis(250)).await;
    assert_js_true(
        page,
        harness,
        &format!("{label} reopened for outside click"),
        "document.querySelector('[data-testid=\"composer-popup-select\"]')",
    )
    .await?;
    run_browser_script(page, harness, "outside click close", "const target = document.querySelector('header'); if (!target) throw new Error('missing header'); target.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, composed: true }));").await?;
    sleep(Duration::from_millis(500)).await;
    assert_js_true(
        page,
        harness,
        &format!("{label} outside click closed"),
        "!document.querySelector('[data-testid=\"composer-popup-select\"]')",
    )
    .await
}

pub(crate) async fn check_sidebar_thread_menu(page: &Page, harness: &Harness) -> TestResult<()> {
    run_browser_script(
        page,
        harness,
        "focus beta sidebar thread row",
        "const row = document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"thread-beta-e2e\"]'); if (!row) throw new Error('missing beta sidebar thread row'); const select = row.querySelector('[data-testid=\"sidebar-thread-select\"]'); if (!select) throw new Error('missing beta sidebar thread select'); select.focus();",
    )
    .await?;
    sleep(Duration::from_millis(100)).await;
    run_browser_script(
        page,
        harness,
        "focus beta sidebar thread menu trigger",
        "const row = document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"thread-beta-e2e\"]'); const trigger = row && row.querySelector('[data-testid=\"sidebar-thread-menu-trigger\"]'); if (!trigger) throw new Error('missing beta sidebar menu trigger'); trigger.focus();",
    )
    .await?;
    sleep(Duration::from_millis(100)).await;
    run_browser_script(page, harness, "enter opens beta sidebar menu", "const row = document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"thread-beta-e2e\"]'); const trigger = row && row.querySelector('[data-testid=\"sidebar-thread-menu-trigger\"]'); if (!trigger) throw new Error('missing beta sidebar menu trigger'); trigger.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', keyCode: 13, which: 13, bubbles: true }));").await?;
    sleep(Duration::from_millis(250)).await;
    assert_js_true(
        page,
        harness,
        "sidebar thread menu opens from keyboard",
        "(() => { const row = document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"thread-beta-e2e\"]'); const menu = row && row.querySelector('[data-testid=\"sidebar-thread-menu\"]'); return Boolean(menu && getComputedStyle(menu).display !== 'none'); })()",
    )
    .await?;
    assert_js_true(
        page,
        harness,
        "sidebar thread menu opens to the right and every edge remains clickable",
        "(() => { \
            const row = document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"thread-beta-e2e\"]'); \
            const trigger = row && row.querySelector('[data-testid=\"sidebar-thread-menu-trigger\"]'); \
            const menu = row && row.querySelector('[data-testid=\"sidebar-thread-menu\"]'); \
            const sidebar = document.querySelector('[data-testid=\"sidebar\"]'); \
            if (!trigger || !menu || !sidebar || getComputedStyle(menu).display === 'none') return false; \
            const triggerRect = trigger.getBoundingClientRect(); \
            const menuRect = menu.getBoundingClientRect(); \
            const sidebarRect = sidebar.getBoundingClientRect(); \
            const y = menuRect.top + menuRect.height / 2; \
            const visibleAt = (x) => { const topElement = document.elementFromPoint(x, y); return Boolean(topElement && menu.contains(topElement)); }; \
            return menuRect.left >= triggerRect.right - 1 \
                && menuRect.right > sidebarRect.right \
                && menuRect.right <= window.innerWidth - 1 \
                && menuRect.width <= 140 \
                && visibleAt(menuRect.left + 8) \
                && visibleAt(menuRect.right - 8); \
        })()",
    )
    .await?;
    assert_js_true(
        page,
        harness,
        "sidebar thread menu offers rename and archive actions",
        "(() => { const menu = [...document.querySelectorAll('[data-testid=\"sidebar-thread-menu\"]')].find((candidate) => getComputedStyle(candidate).display !== 'none'); if (!menu) return false; const items = [...menu.querySelectorAll('[role=\"menuitem\"]')].map((item) => item.textContent.trim()); return items.length === 2 && items[0] === 'Rename chat' && items[1] === 'Archive chat'; })()",
    )
    .await?;
    run_browser_script(page, harness, "outside click close", "const target = document.querySelector('header'); if (!target) throw new Error('missing header'); target.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, composed: true }));").await?;
    sleep(Duration::from_millis(250)).await;
    assert_js_true(
        page,
        harness,
        "sidebar thread menu closes on outside click",
        "(() => { const row = document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"thread-beta-e2e\"]'); const menu = row && row.querySelector('[data-testid=\"sidebar-thread-menu\"]'); return Boolean(menu && getComputedStyle(menu).display === 'none'); })()",
    )
    .await?;
    run_browser_script(page, harness, "click beta sidebar archive action", "const row = document.querySelector('[data-testid=\"sidebar-thread-row\"][data-thread-id=\"thread-beta-e2e\"]'); if (!row) throw new Error('missing beta sidebar thread row'); const trigger = row.querySelector('[data-testid=\"sidebar-thread-menu-trigger\"]'); if (!trigger) throw new Error('missing beta sidebar menu trigger'); trigger.focus(); trigger.click(); const menu = row.querySelector('[data-testid=\"sidebar-thread-menu\"]'); const item = menu && menu.querySelector('[data-testid=\"conversation-archive\"]'); if (!item) throw new Error('missing beta sidebar archive action'); item.click();").await?;
    wait_fake_log_contains_all(
        harness,
        "beta sidebar archive request",
        &["thread/archive", "thread-beta-e2e"],
    )
    .await
}

pub(crate) async fn assert_clickable_elements_in_viewport(
    page: &Page,
    harness: &Harness,
    label: &str,
    selector: &str,
) -> TestResult<()> {
    let selector = serde_json::to_string(selector)?;
    assert_js_true(
        page,
        harness,
        label,
        &format!(
            "(() => {{ \
                const elements = [...document.querySelectorAll({selector})].filter((element) => getComputedStyle(element).display !== 'none'); \
                return elements.length > 0 && elements.every((element) => {{ \
                    const rect = element.getBoundingClientRect(); \
                    const x = rect.left + rect.width / 2; \
                    const y = rect.top + rect.height / 2; \
                    const topElement = document.elementFromPoint(x, y); \
                    return rect.width > 0 && rect.height > 0 \
                        && rect.left >= 0 && rect.right <= window.innerWidth \
                        && rect.top >= 0 && rect.bottom <= window.innerHeight \
                        && Boolean(topElement && (topElement === element || element.contains(topElement))); \
                }}); \
            }})"
        ),
    )
    .await
}

// --- Fake log assertions (no browser dependency) ---

pub(crate) fn assert_fake_log_contains_all(
    harness: &Harness,
    label: &str,
    needles: &[&str],
) -> TestResult<()> {
    let contents = fs::read_to_string(&harness.fake_log)?;
    if contents
        .lines()
        .any(|line| needles.iter().all(|needle| line.contains(needle)))
    {
        Ok(())
    } else {
        Err(test_error(format!(
            "fake app-server log missing {label}: {}",
            needles.join(" + ")
        )))
    }
}

pub(crate) async fn wait_fake_log_contains_all(
    harness: &Harness,
    label: &str,
    needles: &[&str],
) -> TestResult<()> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if assert_fake_log_contains_all(harness, label, needles).is_ok() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return assert_fake_log_contains_all(harness, label, needles);
        }
        sleep(Duration::from_millis(100)).await;
    }
}

pub(crate) fn assert_fake_log_count_exactly(
    harness: &Harness,
    label: &str,
    needles: &[&str],
    expected_count: usize,
) -> TestResult<()> {
    let contents = fs::read_to_string(&harness.fake_log)?;
    let count = contents
        .lines()
        .filter(|line| needles.iter().all(|needle| line.contains(needle)))
        .count();
    if count == expected_count {
        Ok(())
    } else {
        Err(test_error(format!(
            "fake app-server log count mismatch for {label}: got {count} expected {expected_count}"
        )))
    }
}

// --- Private helpers ---

async fn open_select_with_keyboard(page: &Page, harness: &Harness, label: &str) -> TestResult<()> {
    let label_json = serde_json::to_string(label)?;
    let script = format!(
        "(() => {{ const trigger = document.querySelector('button[aria-label=' + {label_json} + ']'); if (!trigger) throw new Error('missing trigger'); trigger.focus(); trigger.click(); return true; }})()"
    );
    run_browser_script(page, harness, &format!("{label} open"), &script).await?;
    sleep(Duration::from_millis(250)).await;
    assert_js_true(
        page,
        harness,
        &format!("{label} popup opened"),
        "document.querySelector('[data-testid=\"composer-popup-select\"]')",
    )
    .await
}

async fn close_select_with_escape(page: &Page, harness: &Harness, label: &str) -> TestResult<()> {
    run_browser_script(page, harness, "escape key", "document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', keyCode: 27, which: 27, bubbles: true })); let el = document.activeElement; if (el) el.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', keyCode: 27, which: 27, bubbles: true }));").await?;
    sleep(Duration::from_millis(250)).await;
    assert_js_true(
        page,
        harness,
        &format!("{label} popup closed on Escape"),
        "!document.querySelector('[data-testid=\"composer-popup-select\"]')",
    )
    .await
}

async fn wait_for_select_search_popup(
    page: &Page,
    harness: &Harness,
    label: &str,
) -> TestResult<()> {
    assert_js_true(
        page,
        harness,
        &format!("{label} search popup"),
        "(() => { const popup = document.querySelector('[data-testid=\"composer-popup-select\"]'); const input = document.querySelector('[data-testid=\"composer-select-search\"]'); return Boolean(popup && input); })()",
    )
    .await
}

async fn start_partial_before_final_watch(page: &Page) -> TestResult<()> {
    let partial = serde_json::to_string(PARTIAL)?;
    let final_text = serde_json::to_string(FINAL)?;
    let script = format!(
        r#"() => {{
          const partial = {partial};
          const finalText = {final_text};
          window.__codexFastUiPartialBeforeFinalSeen = false;
          window.__codexFastUiLiveSubmitTimeline = [];
          window.__codexFastUiPartialBeforeFinalObserver?.disconnect?.();
          let lastState = '';
          const check = () => {{
            const text = document.body?.textContent || '';
            const hasPartial = text.includes(partial);
            const hasFinal = text.includes(finalText);
            const state = `${{hasPartial}}:${{hasFinal}}:${{text.length}}`;
            if (state !== lastState) {{
              lastState = state;
              window.__codexFastUiLiveSubmitTimeline.push({{
                atMs: Math.round(performance.now()),
                hasPartial,
                hasFinal,
                textLength: text.length,
                tail: text.slice(-500),
              }});
            }}
            if (hasPartial && !hasFinal) {{
              window.__codexFastUiPartialBeforeFinalSeen = true;
            }}
          }};
          const observer = new MutationObserver(check);
          observer.observe(document.body, {{
            childList: true,
            subtree: true,
            characterData: true,
          }});
          window.__codexFastUiPartialBeforeFinalObserver = observer;
          check();
          return true;
        }}"#
    );
    let _: bool = timeout(Duration::from_secs(5), page.evaluate_function(script))
        .await
        .map_err(|_| test_error("timed out starting partial watch"))??
        .into_value()
        .unwrap_or(false);
    Ok(())
}

async fn wait_for_partial_before_final_or_final(
    page: &Page,
    timeout_secs: u64,
) -> TestResult<bool> {
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    loop {
        let state: String = timeout(
            Duration::from_secs(5),
            page.evaluate_function(
                r#"() => JSON.stringify({
                  partialSeen: window.__codexFastUiPartialBeforeFinalSeen === true,
                  hasFinal: (document.body?.textContent || '').includes('LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE'),
                })"#,
            ),
        )
        .await
        .ok()
        .and_then(|r| r.ok())
        .and_then(|r| r.into_value().ok())
        .unwrap_or_default();
        if state.contains(r#""partialSeen":true"#) {
            return Ok(true);
        }
        if state.contains(r#""hasFinal":true"#) || Instant::now() >= deadline {
            return Ok(false);
        }
        sleep(Duration::from_millis(100)).await;
    }
}

pub(crate) async fn body_text(page: &Page) -> TestResult<String> {
    let result = timeout(
        Duration::from_secs(5),
        page.evaluate_function("() => (document.body && document.body.textContent) || ''"),
    )
    .await
    .map_err(|_| test_error("timed out evaluating body text"))??;
    Ok(result.into_value()?)
}

pub(crate) async fn capture_snapshot(page: &Page, artifact_dir: &Path, label: &str) {
    write_artifacts(page, artifact_dir, label).await;
}

pub(crate) async fn write_visual_snapshot(page: &Page, path: &Path) -> TestResult<()> {
    let parent = path
        .parent()
        .ok_or_else(|| test_error("visual snapshot has no parent directory"))?;
    fs::create_dir_all(parent)?;
    let png = timeout(
        Duration::from_secs(10),
        page.screenshot(chromiumoxide::page::ScreenshotParams::builder().build()),
    )
    .await
    .map_err(|_| test_error("timed out capturing visual snapshot"))??;
    fs::write(path, png)?;
    Ok(())
}

pub(crate) fn normalize_visual_snapshots(path: &Path) -> TestResult<()> {
    let mut snapshots = fs::read_dir(path)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|entry| {
            entry
                .extension()
                .is_some_and(|extension| extension == "png")
        })
        .collect::<Vec<_>>();
    snapshots.sort();
    if snapshots.is_empty() {
        return Ok(());
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/visual-diff.py");
    let mut command = Command::new("python3");
    command
        .arg(script)
        .arg("--normalize-subpixel")
        .args(snapshots);
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(test_error("visual snapshot normalization failed").into())
    }
}

pub(crate) async fn fail_with_artifacts(
    page: &Page,
    artifact_dir: &Path,
    message: &str,
) -> TestResult<()> {
    let _ = fs::create_dir_all(artifact_dir);
    let _ = fs::write(artifact_dir.join("failure-message.txt"), message);
    write_artifacts(page, artifact_dir, "failure").await;
    Err(test_error(format!(
        "{message}; artifacts in {}",
        artifact_dir.display()
    )))
}

async fn write_artifacts(page: &Page, artifact_dir: &Path, label: &str) {
    let _ = fs::create_dir_all(artifact_dir);
    if let Ok(text) = body_text(page).await {
        let _ = fs::write(artifact_dir.join(format!("{label}-body.txt")), text);
    }
    if let Ok(html) = page.content().await {
        let _ = fs::write(artifact_dir.join(format!("{label}.html")), html);
    }
    if let Ok(Ok(result)) = timeout(
        Duration::from_secs(5),
        page.evaluate_function("() => JSON.stringify(window.__cfuTerminalTrace || null)"),
    )
    .await
    {
        if let Ok(trace) = result.into_value::<String>() {
            if trace != "null" {
                let _ = fs::write(
                    artifact_dir.join(format!("{label}-terminal-trace.json")),
                    trace,
                );
            }
        }
    }
    if let Ok(png) = timeout(
        Duration::from_secs(5),
        page.screenshot(chromiumoxide::page::ScreenshotParams::builder().build()),
    )
    .await
    {
        if let Ok(bytes) = png {
            let _ = fs::write(artifact_dir.join(format!("{label}.png")), bytes);
        }
    }
}

async fn chrome_executable(artifact_dir: &Path) -> TestResult<PathBuf> {
    if let Ok(path) = env::var("CHROMIUMOXIDE_CHROME") {
        return Ok(PathBuf::from(path));
    }
    if let Some(path) = find_local_chrome() {
        fs::write(
            artifact_dir.join("chrome-source.txt"),
            path.display().to_string(),
        )?;
        return Ok(path);
    }
    let download_path = Path::new("target/chromiumoxide-browser");
    tokio::fs::create_dir_all(download_path).await?;
    let fetcher = BrowserFetcher::new(
        BrowserFetcherOptions::builder()
            .with_path(download_path)
            .build()
            .map_err(|error| test_error(error.to_string()))?,
    );
    let info = fetcher.fetch().await?;
    Ok(info.executable_path)
}

fn find_local_chrome() -> Option<PathBuf> {
    let home = env::var_os("HOME").map(PathBuf::from)?;
    let candidates = [
        home.join(".agent-browser/browsers/chrome-149.0.7827.115/chrome"),
        home.join(".cache/puppeteer/chrome/linux-148.0.7778.167/chrome-linux64/chrome"),
    ];
    candidates.into_iter().find(|c| c.is_file())
}

fn resolve_bundle_dir(repo_root: &Path) -> TestResult<PathBuf> {
    let configured_bundle_dir = env::var_os("CODEX_FAST_UI_E2E_BUNDLE_DIR").map(PathBuf::from);
    let path = configured_bundle_dir
        .clone()
        .unwrap_or_else(|| repo_root.join("target/dx-test/chromiumoxide-live-submit/bundle"));
    if configured_bundle_dir.is_none()
        && (!bundle_ready(&path) || bundle_is_stale(repo_root, &path)?)
    {
        build_bundle(repo_root)?;
    }
    if bundle_ready(&path) {
        return Ok(path);
    }
    let web_path = path.join("web");
    if bundle_ready(&web_path) {
        return Ok(web_path);
    }
    Err(test_error(format!(
        "missing Dioxus server bundle: {}; run `cargo xtask e2e --build-only`",
        path.display()
    )))
}

fn bundle_ready(path: &Path) -> bool {
    path.join("server").is_file() && path.join("public").is_dir()
}

fn bundle_is_stale(repo_root: &Path, bundle_dir: &Path) -> TestResult<bool> {
    let Some(stamp_mtime) = bundle_dir
        .join(".bundle-stamp")
        .metadata()
        .and_then(|metadata| metadata.modified())
        .ok()
    else {
        return Ok(true);
    };
    for path in bundle_inputs(repo_root) {
        if path.exists() && has_file_newer_than(&path, stamp_mtime)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn bundle_inputs(repo_root: &Path) -> Vec<PathBuf> {
    [
        "src",
        "public",
        "Cargo.toml",
        "Cargo.lock",
        "Dioxus.toml",
        "package.json",
        "package-lock.json",
    ]
    .into_iter()
    .map(|path| repo_root.join(path))
    .collect()
}

fn has_file_newer_than(path: &Path, cutoff: SystemTime) -> TestResult<bool> {
    let metadata = fs::metadata(path)?;
    if metadata.is_file() {
        return Ok(metadata.modified()? > cutoff);
    }
    if !metadata.is_dir() {
        return Ok(false);
    }
    for entry in fs::read_dir(path)? {
        if has_file_newer_than(&entry?.path(), cutoff)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn build_bundle(repo_root: &Path) -> TestResult<()> {
    let status = Command::new("cargo")
        .current_dir(repo_root)
        .arg("run")
        .arg("--quiet")
        .arg("--manifest-path")
        .arg("xtask/Cargo.toml")
        .arg("--")
        .arg("e2e")
        .arg("--build-only")
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(test_error("failed to build Dioxus bundle via xtask"))
    }
}

fn pick_free_port(start: u16, excluded: Option<u16>) -> TestResult<u16> {
    for port in start..=u16::MAX {
        if Some(port) != excluded && TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return Ok(port);
        }
    }
    Err(test_error(format!(
        "no free port found starting at {start}"
    )))
}

fn http_get_root(addr: &str) -> TestResult<()> {
    let mut stream = TcpStream::connect(addr)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    if response.starts_with("HTTP/1.1 200") || response.starts_with("HTTP/1.0 200") {
        Ok(())
    } else {
        Err(test_error("test UI returned non-200 response"))
    }
}

fn count_alpha_thread_reads(fake_log: &Path) -> TestResult<usize> {
    let contents = fs::read_to_string(fake_log)?;
    Ok(contents
        .lines()
        .filter(|line| line.contains("thread/read") && line.contains(ALPHA_THREAD_ID))
        .count())
}

fn process_exited(child: &Child) -> TestResult<bool> {
    let pid = child.id().to_string();
    let status = Command::new("kill").arg("-0").arg(pid).status()?;
    Ok(!status.success())
}

fn kill_process_group(pid: u32) {
    let _ = Command::new("kill")
        .arg("-TERM")
        .arg(format!("-{pid}"))
        .status();
}

fn test_error(message: impl Into<String>) -> Box<dyn Error + Send + Sync> {
    Box::new(std::io::Error::other(message.into()))
}

fn log_line(artifact_dir: &Path, message: &str) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let line = format!("{now} {message}\n");
    let path = artifact_dir.join("test.log");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = file.write_all(line.as_bytes());
    }
}
