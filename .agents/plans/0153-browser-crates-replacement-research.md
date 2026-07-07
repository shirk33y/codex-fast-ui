# browser crate replacement research

## Goal

Compare `chromiumoxide` and `headless_chrome` as Rust-only replacements for `playwright-rs` in the E2E harness.

## Local baseline

- Current harness is async/tokio-based and uses `playwright-rs 0.14.0` behind the `playwright-e2e` feature.
- It launches Chromium, opens `http://127.0.0.1`, waits for text, clicks/fills/presses, runs JS, installs init scripts, records console/request/response/websocket logs, and writes HTML/DOM/screenshot artifacts.

Refs:

- `Cargo.toml`
- `tests/e2e_support.rs`

## External evidence

### chromiumoxide

- Latest docs/crate page: `chromiumoxide 0.9.1`
- Latest GitHub release: `v0.9.1`, released `25 Feb 2026`
- Docs describe it as a high-level CDP API for launching Chromium/Chrome.
- Example API is async with `#[tokio::main]`, `Browser::launch(...)`, `new_page(...)`, `find_element(...).click().type_str(...).press_key(...)`, and `wait_for_navigation().content()`.
- Docs list `tokio`, `reqwest`, `async-tungstenite`, and optional `chromiumoxide_fetcher`; compile cost is called out as significant.

Links:

- https://docs.rs/chromiumoxide/latest/chromiumoxide/
- https://github.com/mattsse/chromiumoxide/releases

### headless_chrome

- Latest docs/crate page: `headless_chrome 1.0.22`
- Latest GitHub release: `1.0.22`, released `11 Jun 2026`
- Docs describe it as a Rust CDP controller for headless Chrome/Chromium.
- Quick start is sync/blocking: `Browser::default()`, `new_tab()`, `navigate_to()`, `wait_for_element(...)?`, `type_str(...)?`, `press_key(...)?`, `capture_screenshot(...)`, `call_js_fn(...)`.
- Docs explicitly call out automatic downloading of known-good Chromium binaries for Linux/Mac/Windows.

Links:

- https://docs.rs/headless_chrome/latest/headless_chrome/
- https://github.com/rust-headless-chrome/rust-headless-chrome/releases

## Recommendation

Pick `chromiumoxide` first.

Reason: it is Rust-native, avoids npm/node, and its async API fits the current harness with less glue. `headless_chrome` is also Rust-native and stable-looking, but its sync/blocking shape is a worse fit for this repo’s tokio-based harness, so migration cost is higher.

## Migration cost estimate

- `chromiumoxide`: moderate. Likely a mostly mechanical swap for launch, navigation, wait/find, click/fill/press, JS eval, and artifact capture.
- `headless_chrome`: higher. Likely needs more wrapper code to bridge the sync API into the existing async test flow.

## Next step

Prototype only the smallest harness adapter against a static localhost page and measure startup/runtime before committing to a full swap.

## Experiment result (2026-07-08)

Status: **PASS** — chromiumoxide handles the full live-submit E2E flow.

Test: `tests/e2e_chromiumoxide_live_submit.rs` → `e2e_chromiumoxide_live_submit_basic`
Command: `cargo test --features chromiumoxide-e2e --test e2e_chromiumoxide_live_submit -- --ignored --nocapture`
Runtime: ~6.6s (after initial compile)

Three issues found and fixed during the experiment:

1. **Handler loop breaks on CDP warnings**: The original `tokio::spawn` handler broke out of the
   event drain loop on `event.is_err()`. An early CDP warning kills the message pump, and every
   subsequent `page.evaluate()` / `find_element()` hangs forever with no timeout. Fix: drain all
   events unconditionally (`let _ = event;`).

2. **`new_page(url)` hangs on WASM-heavy pages**: `browser.new_page(real_url)` awaits a oneshot
   channel that never resolves for Dioxus/WASM pages. The page loads and Chrome renders it (verified
   by server logs showing WS connections), but chromiumoxide's internal lifecycle wait never fires.
   Fix: open `about:blank` first (resolves instantly), then `page.goto(url)`.

3. **`innerText` misses virtualized/sidebar text**: `document.body.innerText` omits text inside
   elements with `content-visibility: auto` and clipped nodes. The sidebar thread names ("Beta
   prompt target") are in the DOM (`outerHTML` confirms) but invisible to `innerText`. Fix: use
   `document.body.textContent` instead.

Also: `page.evaluate("(expr)")` triggers chromiumoxide's arrow-function detection heuristic
(`is_likely_js_function` sees the leading `(` and tries `skip_args`). Use `evaluate_function`
with `"() => ..."` to bypass this.

Chrome binary: found locally at `~/.agent-browser/browsers/chrome-149.0.7827.115/chrome`.
Fetcher path (`chromiumoxide = { features = ["fetcher", "rustls", "zip8"] }`) is wired but
not exercised because a local Chrome was available. Zero-Node/npm is confirmed viable.

Artifacts: `.agents/artifacts/0153-playwright-rs-live-submit-rust-test/chromiumoxide-live-submit-basic/`
  - `test.log` — step-by-step timestamps
  - `final.png` / `final.html` / `final-body.txt` — successful submit state
  - `before-submit.*` — pre-submit state
  - `probe-NN-body.txt` — incremental body text snapshots during polling


## GitHub issues survey (2026-07-08)

Queried open issues on `mattsse/chromiumoxide`. Findings relevant to our migration:

### Issues that directly affect our test harness

- **#292 `find_element` hangs on invisible element** — by design, `find_element` waits
  indefinitely for the element to become visible. There is no built-in timeout. Workaround:
  wrap every `find_element` in `tokio::time::timeout` or use a polling loop with
  `evaluate_function("() => document.querySelector(sel)")` which returns immediately. Our
  `wait_for_body_text` / `wait_for_selected_thread` polling pattern already avoids this; but
  direct `find_element` calls in click/submit helpers should be wrapped.

- **#320 Click hangs indefinitely, JS click does not** — `element.click().await` can hang on
  any element. `page.evaluate("document.querySelector(sel).click()")` works as a fallback.
  This is a known, unfixed, fundamental issue. Mitigation: prefer JS `.click()` via
  `evaluate_function` for clicks that don't need real CDP mouse events. Our flow functions
  use `click_thread_row` and `submit_prompt_text` — both should have a JS-click fallback path.

- **#321 `save_screenshot` hangs indefinitely** — related to #320. Same root cause (CDP
  response oneshot never resolves). Our `write_artifacts` already wraps screenshot in a
  5s `tokio::time::timeout`, so we're protected. If it starts timing out, switch to
  `page.evaluate_function` + canvas capture as fallback.

- **#310 `Page::goto` returns timeout after 30s** — the default request_timeout is 30s. For
  slow-loading pages this is a hard error. We already set `request_timeout(30s)` and our
  Dioxus server is local/fast, so low risk. But if we ever test against a remote target,
  bump this.

- **#306 Argument parsing regression (0.8→0.9)** — `BrowserConfigBuilder::arg("--kiosk=about:blank")`
  fails because it treats the entire string as the key. Use `.arg("--kiosk")` + separate
  value, or avoid `=`-style args. We don't use this pattern currently.

- **#287 WebSocket error on `.close()`** — `browser.close().await` logs
  `WS Connection error: Ws(Protocol(ResetWithoutClosingHandshake))` at ERROR level. This is
  cosmetic (the browser does close) but noisy. Our handler loop drains unconditionally so it
  doesn't hang, but the log line will appear. Acceptable.

### Issues that are NOT problems for us

- **#317 HeadlessMode API break in 0.9.0** — we use `.no_sandbox()` and the default headless
  mode; not affected.
- **#293 Hangs when clearing cookies** — we don't clear cookies.
- **#266 EventFrameRequestedNavigation deserialization** — we don't listen to navigation events.
- **#296 Get element by NodeId/BackendNodeId** — we use CSS selectors via `find_element`.

### Summary for migration

The three issues that will bite us during the 6-case migration are #292 (find_element hang),
#320 (click hang), and #321 (screenshot hang). All three are the same underlying pattern:
chromiumoxide CDP oneshot channels that never resolve. The mitigation is uniform:

1. Wrap every CDP-blocking call (`find_element`, `click`, `screenshot`, `goto`) in
   `tokio::time::timeout`.
2. For clicks, prefer `evaluate_function("() => document.querySelector(sel).click()")` as
   the primary path — it's faster and doesn't hang.
3. For screenshots, keep the existing timeout wrapper.

The experiment already proved these mitigations work. The migration plan stands.
