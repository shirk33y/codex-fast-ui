# codex-fast-ui

## Rendering parity

- `extracted/` holds the Codex Desktop app bundle (asar-unpacked webview assets).
  It is the ground truth for rendering. Index it as
  `var-home-shirk3y-work-codex-fast-ui-extracted` via CMM.
- Always compare against desktop before deciding how a block renders: hidden vs
  visible, collapsible vs inline, indent level, display name, icon, status.
  Don't guess from the codex CLI/tui or from memory.
- Use `.agents/scripts/` tooling (analyze-render-rules, normalize-dom,
  compare-conversation-rendering) to diff our render against the desktop dump.
- When porting code from upstream Codex, Codex Desktop, codex-clients, or any
  other external project, record a GitHub permalink for every copied or closely
  adapted source. The reference must include the repository URL, commit hash,
  file path, and line number(s), not a branch-relative or local-only path.
- For turn work summaries, use `event_msg.task_complete.duration_ms` from the
  session transcript. Desktop shows turn-level `Worked for ...` rows; do not
  render one visible row per `exec_command`, and do not estimate duration from
  timestamps when `duration_ms` exists.
- Screenshot comparison against codex-web showed that compact desktop parity for
  the current local thread hides reasoning rows, command/work rows, search rows,
  and low-value tool-status rows (`get_goal`, workspace dependency load, MCP
  listing, automation suggestions). Prefer hiding these until a live desktop DOM
  capture proves they should be visible.
- Patch/file changes should render as a stack aligned with assistant content:
  summary label (`Created/Edited N files`), document resource card, then diff
  card with `+N/-N`, `Undo`, `Review`, and `Details`.

## Workflow efficiency

- Batch related edits across files before verification. Prefer one larger
  coherent patch over many tiny edit/check loops.
- Do not run clippy, pre-commit, browser E2E, or broad verification after every
  small change. Use focused compile/test checks while fixing, then run the full
  required verification once near the end.
- For quick Rust unit-test verification, do not use narrow `cargo test` filters
  just to save time. Run the full relevant suite instead, because it completes
  in a few seconds anyway. Keep output quiet by default and print only failures
  or other actionable errors so the transcript stays compact.
- Prefer the fastest decisive diagnostic over slow exploration. Minimize tool
  calls by testing the narrow boundary that proves where the bug lives: capture
  raw app-server WS events before debugging UI rendering, inspect one focused log
  window before broad greps, run one targeted Rust test before clippy, and use a
  direct protocol/script repro before clicking through the browser.
- When choosing between several non-trivial approaches where the wrong choice
  would burn significant time or tokens, do not drift through all options
  serially. Either spawn a few focused read-only subagents to research the
  options in parallel, or pause with a compact decision brief: risks, benefits,
  possible improvements, alternatives, and concrete ideas. Ask the user key
  questions only when not actively pursuing a non-interruptible `@goal`.
- Use `git commit --no-verify` when the staged change touches documentation
  only, including `.agents/` notes, todos, plans, and `AGENTS.md`.

## Project .agents

- Use `.agents/handoffs/` for compact next-thread startup notes tied to this
  repo. Keep them committed when they are part of active project handoff.

## Dioxus dev server

- Before trusting any browser-visible build error, clean isolated test Dioxus
  processes with `scripts/stop-stale-dioxus.sh`. Use
  `scripts/stop-stale-dioxus.sh --dev` only when intentionally stopping the
  interactive dev server. Old `dx serve` processes keep serving stale
  WASM/build overlays and have repeatedly made fixed code look broken.
- If the browser reports `root is undefined`, `NS_ERROR_CORRUPTED_CONTENT`, or
  a blocked `/wasm/codex-fast-ui.js` MIME type, suspect a stale generated
  Dioxus `server-*` process before changing UI code. For test runs, run
  `scripts/stop-stale-dioxus.sh`; for the interactive server, ask or explicitly
  use `scripts/stop-stale-dioxus.sh --dev`. If the error persists after a
  browser reload, remove `.tmp/dx-session-cache` and `target/dx-dev` before
  restarting dev.
- Preferred local restart:
  `scripts/dev.sh`
  (starts web by default, manages app-server, and uses `--hot-reload false`
  to avoid stale interpreter bundles). Use `scripts/dev.sh blitz` only for the
  secondary native renderer.
- Browser/E2E tests must not use the interactive dev port `10000` by default.
  Start at `10110` for test UI and `10111` for fake app-server unless a script
  has an explicit override. Tests should fail if an explicit test port is
  occupied; do not kill listeners on `10000`.
- `dx serve` already owns filesystem watching. Keep test launches on `--watch
  true`, `--force-sequential true`, a per-test `--session-cache-dir`, and an
  isolated `CARGO_TARGET_DIR` under `target/dx-test/`; do not wrap it in an extra
  cargo-watch loop.
- Every script that starts `dx serve` for test or capture work, including
  `.agents/scripts/`, must set both `CARGO_TARGET_DIR` and
  `CARGO_BUILD_TARGET_DIR` to a per-script path under `target/dx-test/`.
- For browser performance profiling, use the opt-in Cargo profile
  `wasm-profiling` via `scripts/dev.sh --profile`. It passes
  `dx serve --profile wasm-profiling --debug-symbols true --keep-names`, which
  keeps Rust/WASM function names in traces without changing the normal
  `scripts/dev.sh` flow.
- `scripts/dev.sh` uses `target/dx-dev` for the interactive Dioxus target dir.
  Dioxus appends its own `dx/` segment under `CARGO_TARGET_DIR`, so do not set
  the default to `target/dx`; that creates confusing `target/dx/dx/...` paths.
- `scripts/dev.sh` is guarded by `.tmp/dev.lock`. A second launcher must exit
  instead of starting another `dx serve`; this prevents the old launcher cleanup
  from killing the app-server underneath the new one.
- `scripts/dev-launcher-test.sh` reproduces the duplicate-launcher failure mode
  by holding the lock and asserting that a second `scripts/dev.sh` exits fast.
  Its `dx serve` path must use a test-only `CODEX_FAST_UI_DX_TARGET_DIR`, never
  the interactive `target/dx-dev` tree.
- `public/codex-dioxus-ui-session.jsonl` is newline-delimited JSON. Keep the
  `.jsonl` extension; Dioxus tries to minify `.json` assets and reports JSONL as
  `Failed to minify json: trailing characters`.

## Live conversation testing

- The current app-server path is WebSocket JSON-RPC plus Dioxus server
  functions. For live turn updates, always compare behavior against the TUI in
  `~/stuff/codex` before changing protocol flow; TUI is the source of truth for
  app-server event handling. `turn/started`, item notifications, pending-request
  requests, and `turn/completed` should drive local state from app-server WS
  events. Repeated `thread/read` polling is a fallback/debug smell, not an
  acceptable substitute for streaming.
- Dioxus `ServerEvents<T>` is real SSE: the server response is
  `text/event-stream`, each `SseTx::send` becomes an SSE event, and the wasm
  client reads the fetch `bytes_stream()` line-by-line before `recv()`
  deserializes each event. Keep live-turn work on `stream_turn_events`; do not
  replace it with repeated `stream_turn_updates` calls except as a narrow
  diagnostic. If backend logs show spaced events but the DOM only changes after
  completion, instrument the browser path from `events.recv()` to signal update
  to render/yield/repaint before changing protocol shape.
- Treat `tests/e2e_chromiumoxide_live_submit.rs` as the regression boundary
  for "prompt submitted but response appears only after refresh". It should
  cover New chat, switching chats and prompting, popup/menu behavior,
  autoscroll, and live response visibility.
- Do not run browser/E2E tests without asking first. They are allowed only after
  the Rust/protocol coverage for the current slice is complete.
- Keep chromiumoxide live conversation E2E sequential for now: one ignored Rust
  test should own one `dx serve`, one fake app-server, and the full flow so
  Dioxus compiles once. Revisit parallelization later if it can share one
  compiled/server instance or otherwise avoid per-test Dioxus target dirs; port
  isolation alone isolates HTTP/fake app-server state, not build/cache
  contention.
- Prefer running that Rust E2E over ad hoc `agent-browser` commands for
  repeatable conversation checks. Keep it quiet: full fake-server, UI, and
  browser logs belong in
  `.agents/artifacts/0153-chromiumoxide-live-submit-rust-test/`; stdout should
  stay to pass/fail status and failure artifact paths.
- Repo-owned browser E2E now belongs in Rust tests plus the fake app-server
  under `scripts/e2e/`; use `agent-browser` only for one-off diagnostics.
- The fake app-server for live E2E must read prompt text from
  `params.input[0].text` on `turn/start`. `params.prompt` is not the app-server
  shape used by this UI.
- Fake or real thread summaries can report `recencyAt`/`updatedAt` in seconds or
  milliseconds. Normalize before rendering relative sidebar times.
- When an E2E failure looks like stale UI state, inspect both the selected
  `?thread=` query string and the fake app-server log before changing the
  renderer.

## Cloudlab triage

- Start with `scripts/health.sh` for the current remote state. It checks the
  `codex-fast-ui.service` unit, the deployed `codex` binary, the web server
  bundle, and localhost `readyz` / `healthz`.
- Use `scripts/logs.sh --since '2026-07-03 20:10:20' --tail 20` for a narrow
  journal window, or `--priority warning` to collapse noise. It is the fastest
  way to confirm restart loops, missing binaries, auth failures, and model
  errors on `cloudlab1`.
- If health fails, inspect `systemctl status codex-fast-ui.service` and the two
  deployed paths under `/opt/codex-fast-ui/` before touching the app code.

## Debugging with agent-browser (live desktop DOM)

- `agent-browser` is a standalone browser CLI, cached and runnable via `npx`.
  Prefer it for capturing live Codex Desktop DOM. It launches its own isolated
  browser (no Electron, no flatpak flags), so the React app renders correctly.
- Playwright MCP does not work in this environment. CDP on port 9222 reaches the
  real Electron app but URL navigation breaks the app's React state machine.
  agent-browser avoids both problems.
- Prerequisites: codex-web running at http://127.0.0.1:8214
  (`cd ~/stuff/codex-web && CODEX_CLI_PATH=$(which codex) node src/server/main.js`,
  keep the session alive). It serves the real Codex Desktop webview in a browser.
- Do NOT navigate to `/thread/<id>` directly — the SPA does not load the thread.
  Instead: open root, snapshot the sidebar, click the target chat thread, wait.
- Prefer reusable scripts in `.agents/scripts/` over inline `agent-browser`
  chains. One script per task: capture thread, snapshot block, diff render.
  Naming follows the global `{id:04d}-{dash-case}.mjs` convention.
- Capture pattern (what a script should do):
  1. `agent-browser open http://127.0.0.1:8214/`
  2. `agent-browser snapshot -i` to find the thread's `@ref` in the sidebar
  3. `agent-browser click @ref` then wait a few seconds
  4. `agent-browser eval "<JS>"` to extract `document.querySelector('main').innerHTML`
  5. write the dump to `.agents/artifacts/`
- Useful `agent-browser` commands: `open`, `close`, `snapshot -i`, `click @ref`,
  `fill @ref "text"`, `eval "<expr>"`, `get title`, `get url`, `wait --load networkidle`,
  `screenshot path.png`. The browser persists between commands via a background
  daemon; chaining with `&&` is safe when no intermediate output needs parsing.
- If a capture returns only a tiny HTML shell (roughly 100-200 bytes, usually
  just `<div id="main"></div>`), it captured before WASM mounted or reused a bad
  browser state. Run `agent-browser close`, reopen the URL, wait longer, and
  capture again.
- For Dioxus dev server captures, verify the served fixture first:
  `curl -s http://127.0.0.1:10110/codex-dioxus-ui-session.jsonl | wc -c`
  when the test UI is running on the default test port.
  Keep the active fixture in `public/codex-dioxus-ui-session.jsonl`; Dioxus copies
  that into its generated public output. If the served byte count is stale, run
  `scripts/stop-stale-dioxus.sh` for test servers or
  `scripts/stop-stale-dioxus.sh --dev` for the interactive server before
  trusting a DOM capture.
- The conversation list is cached in browser `localStorage` under
  `codex-fast-ui.conversations.v2`. The legacy
  `codex-fast-ui.conversations` key is intentionally ignored and removed on
  load/save because stale browser origin state has reproduced startup failures
  that survive a hard reload.
- Browser `localStorage` must not change the first hydrated render. Server-side
  fullstack render cannot see browser storage, so initialize UI state from
  deterministic defaults and load browser caches after mount/effect. Violating
  this has reproduced Dioxus `node is undefined` / `tagName` interpreter
  crashes after refresh.
- Thread selection is mirrored into the browser URL as `?thread=<id>`. When
  debugging selection or back/forward behavior, inspect the query string first.
- Treat the DOM capture as a test artifact, not a source file. Store raw/live
  dumps in `.agents/artifacts/`, summarize them with scripts, and compare counts
  like `Ran:`, `Worked for`, raw/developer labels, file-change labels, resource
  cards, and diff rows before changing renderer code.
- When a repeatable debugging breakthrough is found, update this AGENTS.md
  section immediately. Merge into the existing bullets and remove stale wording;
  do not add duplicate tips.
- Current known-good scripts:
  `.agents/scripts/0031-capture-agent-browser-thread.sh` captures a codex-web
  thread selected from the sidebar by visible title; `.agents/scripts/0035-capture-url-dom.sh`
  captures any URL/selector, including a Dioxus test server URL such as
  `http://127.0.0.1:10110/`.
- If a thread is not visible in the codex-web sidebar, prefer copying its local
  JSONL from `~/.codex/sessions/...` into a small fixture and rendering that in
  our app. Direct URL loading is not reliable enough to debug parity.

## Tests

- Test files live alongside the module they test, in the same directory.
- Naming convention: `<module>_test.rs` (e.g. `lifecycle_test.rs` for `lifecycle.rs`).
- Each test file is declared as a module in the parent file:
  ```rust
  #[cfg(test)]
  mod lifecycle_test;
  ```
- Use `#[cfg(test)]` gating on the module declaration, not inside the test file itself.
- Integration tests go in `tests/` at the crate root.
- For the fast Rust unit suite in this repo, run the full suite instead of a narrow `cargo test <name>` slice; it finishes in seconds. Keep output quiet and print only failures.

## File size

- Keep `.rs` files reasonably small: under 500 lines is the target.
- 1000 lines is the hard limit. Split into modules before hitting it.
