#!/usr/bin/env rust-script
// #DESCRIPTION: Chromiumoxide smoke test for a running codex-fast-ui dev server.
// #USAGE: ./.agents/scripts/0162-e2e-rust-smoke.rs
//! ```cargo
//! [package]
//! edition = "2021"
//!
//! [dependencies]
//! anyhow = "1"
//! chromiumoxide = { version = "0.9.1", features = ["fetcher", "rustls", "zip8"] }
//! futures-util = "0.3"
//! tokio = { version = "1", features = ["fs", "macros", "rt-multi-thread", "time"] }
//! ```

use anyhow::{anyhow, Context, Result};
use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::fetcher::{BrowserFetcher, BrowserFetcherOptions};
use futures_util::StreamExt;
use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::time::{sleep, timeout};

const URL: &str = "http://localhost:10000";
const NEW_CHAT_BUTTON_SELECTOR: &str = "[data-testid=\"new-chat-button\"]";

#[tokio::main]
async fn main() -> Result<()> {
    let chrome = chrome_executable().await?;
    let (browser, mut handler) = Browser::launch(
        BrowserConfig::builder()
            .chrome_executable(chrome)
            .no_sandbox()
            .window_size(1280, 800)
            .request_timeout(Duration::from_secs(30))
            .launch_timeout(Duration::from_secs(30))
            .build()
            .map_err(|error| anyhow!(error.to_string()))?,
    )
    .await
    .context("failed to launch chromiumoxide browser")?;

    let handler_task = tokio::spawn(async move { while handler.next().await.is_some() {} });

    let result = async {
        let page = browser
            .new_page("about:blank")
            .await
            .context("failed to open chromium page")?;
        page.goto(URL)
            .await
            .with_context(|| format!("failed to navigate to {URL}"))?;
        wait_for_new_chat_button(&page).await
    }
    .await;

    let close_result = browser.close().await;
    handler_task.abort();
    result?;
    close_result.context("failed to close browser")?;

    println!("ok");
    Ok(())
}

async fn wait_for_new_chat_button(page: &chromiumoxide::Page) -> Result<()> {
    timeout(Duration::from_secs(20), async {
        loop {
            let visible = page
                .evaluate_function(format!(
                    r#"() => {{
                        const button = document.querySelector({selector:?});
                        if (!button) return false;
                        const rect = button.getBoundingClientRect();
                        const style = window.getComputedStyle(button);
                        return rect.width > 0 &&
                            rect.height > 0 &&
                            style.visibility !== "hidden" &&
                            style.display !== "none";
                    }}"#,
                    selector = NEW_CHAT_BUTTON_SELECTOR
                ))
                .await
                .ok()
                .and_then(|result| result.into_value::<bool>().ok())
                .unwrap_or(false);

            if visible {
                return Ok(());
            }

            sleep(Duration::from_millis(250)).await;
        }
    })
    .await
    .map_err(|_| anyhow!("timed out waiting for {NEW_CHAT_BUTTON_SELECTOR} on {URL}"))?
}

async fn chrome_executable() -> Result<PathBuf> {
    if let Ok(path) = env::var("CHROMIUMOXIDE_CHROME") {
        return Ok(PathBuf::from(path));
    }

    if let Some(path) = find_local_chrome() {
        return Ok(path);
    }

    let download_path = Path::new("target/chromiumoxide-browser");
    tokio::fs::create_dir_all(download_path)
        .await
        .context("failed to create chromiumoxide browser cache")?;
    let fetcher = BrowserFetcher::new(
        BrowserFetcherOptions::builder()
            .with_path(download_path)
            .build()
            .map_err(|error| anyhow!(error.to_string()))?,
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
    candidates.into_iter().find(|candidate| candidate.is_file())
}
