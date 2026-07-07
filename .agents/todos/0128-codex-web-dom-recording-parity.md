# Codex-web DOM recording parity tests

## Goal

Build a repeatable browser test harness that connects to the real
`~/stuff/codex-web` Desktop webview server, submits prompts, records every
meaningful DOM change during a turn, and compares that timeline against the
same conversation rendered by `codex-fast-ui`.

## Why

Current parity checks can compare final rendered blocks, but they do not prove
that streaming, status rows, collapses, insert order, or intermediate DOM states
match Desktop behavior while a turn is active. The missing artifact is a
time-ordered DOM mutation trace from the source-of-truth Codex Desktop webview.

## Proposed approach

- Start or attach to `codex-web` at `http://127.0.0.1:8214` using the existing
  `~/stuff/codex` checkout and the local `codex` binary.
- Use `agent-browser` from a project script, not ad hoc manual commands.
- Open the codex-web root, select an existing safe test thread or create a
  disposable one, submit a deterministic prompt, and wait until the turn
  completes.
- Inject a `MutationObserver` before submitting the prompt and record:
  - monotonic timestamp
  - mutation type
  - changed node path
  - normalized text snapshot for the nearest conversation block
  - selected structural HTML for the conversation main area
  - URL thread id and visible thread title
- Store raw traces under `.agents/artifacts/` as newline-delimited JSON. Keep
  any live user text redacted or use a disposable prompt/thread only.
- Replay the same captured session fixture through `codex-fast-ui` on test ports
  `10110`/`10111`, capture its DOM mutation timeline, then compare normalized
  event sequences.

## Script shape

- Add one reusable script in `.agents/scripts/`:
  `0129-record-codex-web-dom-turn.mjs` or the next available id.
- The script should accept:
  - `--codex-web-url`, default `http://127.0.0.1:8214`
  - `--prompt`
  - `--thread-title` or `--new-thread`
  - `--out-dir`
  - `--redact`
- Follow the existing `.agents/scripts/` contract: shebang, `#DESCRIPTION:`,
  and `#USAGE:`.

## Comparison requirements

- Normalize away unstable generated ids, timestamps, cursor positions, and
  framework-internal attributes.
- Preserve ordering of user message insertion, assistant deltas, lifecycle or
  status row changes, tool/file/resource cards, completion state, and scroll
  anchoring markers.
- Report diffs as compact summaries plus links to artifact files, not huge inline
  HTML dumps.
- Prefer final comparison assertions in Rust or a small deterministic Node
  script; keep full browser traces as artifacts.

## Safety constraints

- Do not navigate codex-web directly to `/thread/<id>`; open root and select
  from the sidebar so the SPA state initializes correctly.
- Do not run this against a live user DB unless the thread is explicitly
  disposable or the user asks for a real-thread capture.
- Do not use interactive dev port `10000` for fast-ui E2E; start at `10110` for
  UI and `10111` for fake app-server.
- Keep generated traces out of git unless converted into sanitized fixtures.

## Acceptance criteria

- [ ] One command records a codex-web DOM mutation timeline for a submitted
      prompt.
- [ ] The artifact includes enough data to reconstruct visible conversation
      block changes from prompt submit through turn completion.
- [ ] A matching fast-ui run produces the same class of DOM timeline artifact.
- [ ] A comparator reports missing, reordered, or extra visible states between
      codex-web and fast-ui.
- [ ] The workflow is documented in the script usage text and does not require
      manual browser clicking.
