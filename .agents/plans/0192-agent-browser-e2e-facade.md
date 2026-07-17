# Agent-browser-inspired Rust E2E facade

## Goal

Give `codex-fast-ui` one small, Rust-native browser-control surface whose
operations match the useful, interactive subset of `agent-browser`. An agent
should be able to diagnose a flow manually with `agent-browser`, then port the
same intent into a stable Chromiumoxide E2E test without rebuilding the CLI,
daemon, MCP server, authentication, or profile machinery.

## Starting point

`tests/e2e_chromiumoxide_support.rs` already owns the browser launch, fake
app-server harness, JS evaluation, thread selection, artifact capture, and
screenshots. `tests/e2e_chromiumoxide_flow.rs` composes those free functions
into scenarios. The seam is functional but fragmented: a scenario needs to
know where interaction, wait, diagnostics, and artifact helpers live.

`agent-browser` uses a persistent browser session, a command dispatcher, and
an accessibility-tree snapshot. Its strongest interaction loop is:

1. Open or navigate to the page.
2. Take an interactive snapshot and inspect the available controls.
3. Act on a short-lived element reference.
4. Wait for an observable result and retain a screenshot/DOM artifact on
   failure.

Upstream references for behavior only:

- <https://github.com/vercel-labs/agent-browser/blob/2b202640ee89dc7aadb5e8c9d600e089e9056985/cli/src/native/actions.rs#L1864-L2347>
- <https://github.com/vercel-labs/agent-browser/blob/2b202640ee89dc7aadb5e8c9d600e089e9056985/cli/src/native/snapshot.rs#L216-L588>

Do not copy the upstream implementation wholesale. Reimplement the narrow
interface using the repo's Chromiumoxide and artifact conventions; add a
permalink beside any future closely adapted source.

## Proposed public test API

Introduce `E2ePage` in a new module next to the existing support code. It owns
one `Page`, a reference to the test `Harness`, and the current viewport label.
Its methods return the existing `TestResult` and capture the standard failure
artifacts before returning an interaction error.

Initial operations:

- `open` / `open_mobile`: launch through existing harness helpers.
- `goto`: navigate and wait for the initial UI.
- `click_css`, `click_testid`, `fill_css`, `press`: generic browser actions.
- `eval_json`, `text`, `current_url`: read-only inspection helpers.
- `wait_for_js`, `wait_for_text`, `wait_for_selected_thread`: bounded,
  observable waits; no arbitrary sleeps in scenario tests.
- `screenshot`, `snapshot_artifacts`, `assert_no_js_errors`: retain the
  existing diagnostic contract.
- `select_thread`, `submit_prompt`: application-semantic wrappers retained
  only where they eliminate repeated protocol/UI knowledge.

Scenarios should use this facade, but keep selectors and assertions explicit.
The facade is test-only; it must not become runtime UI state or a browser bridge
inside `src/`.

## Snapshot and element-reference design

### Phase 1: stable locators first

Use `data-testid`, accessible names, and CSS selectors in committed E2E tests.
They are deterministic, reviewable, and map directly to product contracts.
Manual `agent-browser` references such as `@e4` are discovery aids, not a
stable assertion API: their ordinal changes when the DOM or accessibility tree
changes.

### Phase 2: optional discovery snapshot

Add `E2ePage::snapshot_interactive()` only if manual diagnosis keeps paying a
repeated cost. It should query the Chrome accessibility tree and return:

```text
@e1 button "New chat"
@e2 textbox "Message"
@e3 button "Send"
```

The returned `Snapshot` owns a generation number and `ElementRef` values. Any
page mutation invalidates its refs; a later click with an old ref returns a
clear `snapshot ref expired; take a fresh snapshot` error. This prevents the
false confidence that comes from treating an old accessibility node as a live
DOM handle.

Implement the AX/CDP traversal only after confirming Chromiumoxide exposes the
needed command surface cleanly. If it does not, keep Phase 1 rather than adding
a second raw-CDP client beside Chromiumoxide.

## Manual-to-Rust workflow

1. Use `agent-browser` interactively against the isolated local test server:
   `open`, `snapshot -i`, `click`, `fill`, `press`, `get`, `screenshot`.
2. Record the user-visible intent, target label, expected state, and any
   observed selector/test id. Do not paste transient `@eN` values into the
   Rust test.
3. Port it to the equivalent `E2ePage` calls, choosing a stable test id or
   semantic locator and asserting the visible effect.
4. Retain the normal fake app-server log, DOM/HTML, JS-error output, and PNG
   artifacts only on failure.

Later, if repetition proves it useful, add an optional structured action trace
for manual probes (`open`, `click`, `fill`, `press`, `wait`). The trace is a
review aid and can generate a Rust test skeleton, but it must not be accepted
as the test oracle without stable assertions.

## Implementation slices

### Slice 1: facade without behavior change

- Extract non-application-specific existing support helpers into `E2ePage`.
- Keep compatibility wrappers so current tests can migrate incrementally.
- Move one short scenario to the facade as the API proof.
- Add unit coverage for selector quoting, timeout wording, and artifact capture
  on interaction failure.

### Slice 2: migrate live submit and thread navigation

- Convert the shared setup and the new-chat/thread-selection/prompt-submit
  paths in the Chromiumoxide flow and live-submit tests.
- Preserve the existing fake-server log and selected `?thread=` assertions.
- Run the full Rust test suite; do not run browser E2E without asking first.

### Slice 3: decide on AX snapshots

- Make a focused Chromiumoxide/CDP proof that retrieves the AX tree and maps a
  node to a click target.
- Compare a snapshot with `agent-browser` on the same fixture.
- Ship the feature only if refs invalidate correctly and the output improves
  manual diagnosis. Otherwise document the decision to retain stable locators.

## Acceptance criteria

- New E2E scenarios can perform open, inspect, click, fill, key press, wait,
  URL/text read, and screenshot through one test-only facade.
- A failed facade operation emits the existing browser diagnostics and does not
  hide JavaScript errors.
- Existing Chromiumoxide E2E tests retain their current artifact layout and
  fake app-server semantics.
- A manually discovered interaction can be ported as a short, readable Rust
  sequence with stable locator assertions.
- No production code, external browser daemon, or duplicate CDP transport is
  introduced for the MVP.

## Risks and decisions

- The whole agent-browser command catalog is deliberately out of scope. Its
  state persistence, auth, downloads, recording, policy, and multi-tab command
  behavior solve a different problem from deterministic repo E2E.
- Browser E2E is expensive in this repository. Keep `cargo test` as the
  default validation boundary; ask before launching Chromiumoxide E2E.
- Snapshot refs are inherently ephemeral. Stable tests must assert product
  semantics, not ref numbering or serialized accessibility-tree formatting.
