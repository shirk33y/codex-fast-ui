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

- [ ] Sidebar thread overflow menu is visual-only.
  `src/components/sidebar.rs:267-296` renders the `Conversation actions`
  trigger plus `Pin chat` and `Archive chat`, but each click only calls
  `event.stop_propagation()`. `thread/archive` already has a server function in
  `src/app_server.rs:297-309`; wire Archive to it, update sidebar cache through
  existing thread notification/list refresh behavior, and add a confirmation if
  Desktop parity requires one. Pin has no visible fast-ui app-server adapter yet;
  either implement the real contract or hide it until supported.

- [ ] Thread rename/copy/fork/action menu parity is missing from the sidebar.
  The current menu exposes only dead Pin/Archive rows, while parity todo 0113
  calls out rename, copy actions, fork, side chat, heartbeat automation, and
  open-in-new-window. Audit upstream app-server support first. Add only actions
  backed by real contracts; record unsupported Desktop-only actions with a
  permalink and hide the visible menu rows until they work.

- [ ] Interrupt/stop active turn is implemented in app-server adapter but has no
  visible UI control.
  `src/app_server.rs:311-326` exposes `interrupt_turn`, and tests cover the
  `turn/interrupt` payload, but `src/components/shell.rs` and
  `src/components/composer.rs` do not render a stop button while a turn is
  active. Add a visible stop/interrupt command tied to the active thread/turn,
  then cover success, failed response, and late `turn/aborted` state.

- [ ] Steer active turn is implemented in app-server adapter but not surfaced in
  the composer.
  `src/app_server.rs:328-340` starts `steer_turn`, with retry behavior tested in
  app-server tests, but composer submit always goes through prompt start/submit
  semantics. Decide the UX for "send while active" or explicit steer mode,
  route it through `turn/steer`, and cover attachments plus expected-turn-id
  mismatch.

- [ ] Composer status prop is ignored.
  `src/components/composer.rs:32` accepts `status`, but `src/components/composer.rs:48`
  discards it with `let _ = status;`. Either render a compact status near the
  composer controls or remove the prop and push all status through shell-level
  state. If kept, add a render test for submitting, auto-approving, and
  streaming labels.

- [ ] Raw pending-request dismissal replies with empty JSON for unknown request
  kinds.
  `src/components/shell.rs:459-476` renders `Dismiss` for every unhandled
  `PendingAppRequestKind` and responds with `{}`. Audit current app-server
  request methods. For each known request, render an explicit action and
  response payload; for truly unknown requests, label the button as unsupported
  or keep the request visible instead of silently sending an empty result.

- [ ] `status_bar` and `run_status` are legacy parallel rendering paths.
  `src/components/status_bar.rs` renders status rows using
  `src/hooks/run_status.rs`, but search shows no production caller except that
  component itself. The active conversation renderer now uses
  `src/render/tool.rs` and `render_item_with_timing`. Either wire `StatusBar`
  into a current surface intentionally or delete the stale component/hook after
  migrating any still-useful tests.

- [ ] `use_auto_scroll` is a dead Rust hook while scroll behavior lives in JS.
  `src/hooks/auto_scroll.rs:22-25` returns a signal but has no production caller.
  `public/autoscroll.js` currently owns the visible `#scroll-to-bottom` button
  behavior. Decide whether Rust should own this state. If not, remove the hook
  and module export to avoid a misleading partially implemented path.

- [ ] `types::Item` / `ItemKind` look like old run-status compatibility structs.
  `src/types.rs:375-392` defines an alternate item shape with `allow(dead_code)`.
  Verify whether any archive/import/test adapter still needs it. If not, remove
  it alongside the old status-bar path.

## Not counted as stubs

- `src/platform.rs` non-wasm DOM helpers are expected server/test fallbacks.
- `#scroll-to-bottom` in `src/components/shell.rs` has no Rust `onclick`, but it
  is wired by `public/autoscroll.js`.
- `render_item` has `allow(dead_code)` because tests and perf paths call it;
  production uses `render_item_with_timing`.

## Verification checklist

- [ ] Rust tests for each newly wired action or removal.
- [ ] `cargo test -- --quiet`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] Browser smoke only if visible controls or scrolling behavior changes; use
  test ports, not 10000.
