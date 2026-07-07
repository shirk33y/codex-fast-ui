# Fast UI unimplemented controls and stubs

## Audit context

- Scope: Rust/Dioxus fast-ui code under `src/`.
- Discovery pass used CMM first:
  `index_status`, `search_code`, and `search_graph` for button handlers,
  disabled states, placeholders, stubs, `allow(dead_code)`, and app-server
  action adapters.
- This todo tracks user-visible dead controls first, then code paths that should
  either be wired into the app or removed.

## Findings

- [x] Sidebar thread overflow menu is visual-only.
  Archive is now wired to the app-server adapter, updates the sidebar cache, and
  the old visible dead Pin row is hidden. The menu uses the shared headless
  dropdown primitive instead of a focus-only fake popup.

- [x] Thread rename/copy/fork/action menu parity is missing from the sidebar.
  The sidebar action menu now exposes only the app-server backed Archive action.
  Unsupported rename/copy/fork/side-chat/heartbeat/open-window actions remain
  hidden until real local contracts exist; no dead visible menu rows are left.

- [x] Interrupt/stop active turn is implemented in app-server adapter but has no
  visible UI control.
  `src/app_server.rs` exposes `interrupt_turn`; the shell now derives the
  active thread/turn, renders a Stop command, and maps Esc to `turn/interrupt`.
  Helper coverage verifies that only active turns with real thread/turn ids get
  a stop action. Existing state tests cover late `turn/aborted`.

- [x] Steer active turn is implemented in app-server adapter but not surfaced in
  the composer.
  `src/app_server.rs` starts `steer_turn`, with retry behavior tested in
  app-server tests. Composer submit now routes non-empty input through
  `turn/steer` while an active thread/turn is interruptible, preserves
  attachments in the steer payload, and keeps new-chat submit on `turn/start`.

- [x] Composer status prop is ignored.
  Composer now renders compact non-empty status text and has helper coverage for
  blank/trimmed status values.

- [x] Raw pending-request dismissal replies with empty JSON for unknown request
  kinds.
  Unknown pending request kinds now render as unsupported instead of sending an
  empty `{}` response.

- [x] `status_bar` and `run_status` are legacy parallel rendering paths.
  `src/components/status_bar.rs` renders status rows using
  `src/hooks/run_status.rs`, but search shows no production caller except that
  component itself. The active conversation renderer now uses
  `src/render/tool.rs` and `render_item_with_timing`. Either wire `StatusBar`
  into a current surface intentionally or delete the stale component/hook after
  migrating any still-useful tests. Removed the stale component, hook, exports,
  and tests; current terminal hook tests remain.

- [x] `use_auto_scroll` is a dead Rust hook while scroll behavior lives in JS.
  `src/hooks/auto_scroll.rs:22-25` returns a signal but has no production caller.
  `public/autoscroll.js` currently owns the visible `#scroll-to-bottom` button
  behavior. Decide whether Rust should own this state. If not, remove the hook
  and module export to avoid a misleading partially implemented path. Removed the
  unused Rust hook; visible scroll behavior remains JS-owned.

- [x] `types::Item` / `ItemKind` look like old run-status compatibility structs.
  `src/types.rs:375-392` defines an alternate item shape with `allow(dead_code)`.
  Verify whether any archive/import/test adapter still needs it. If not, remove
  it alongside the old status-bar path. Removed the unused compatibility types.

## Not counted as stubs

- `src/platform.rs` non-wasm DOM helpers are expected server/test fallbacks.
- `#scroll-to-bottom` in `src/components/shell.rs` has no Rust `onclick`, but it
  is wired by `public/autoscroll.js`.
- `render_item` has `allow(dead_code)` because tests and perf paths call it;
  production uses `render_item_with_timing`.

## Verification checklist

- [x] Rust tests for each newly wired action or removal.
- [x] `cargo test -- --quiet`
- [x] `cargo clippy --all-targets -- -D warnings`
- [ ] Browser smoke only if visible controls or scrolling behavior changes; use
  test ports, not 10000. Latest attempt used fake app-server/UI ports
  10111/10110 and was blocked before UI assertions because Chromium is not
  installed for Playwright; see ignored artifact
  `.agents/artifacts/0132-browser-smoke-menu-select/browser-smoke.log`.
