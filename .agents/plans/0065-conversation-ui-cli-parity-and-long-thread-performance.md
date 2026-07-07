# Conversation UI CLI Parity and Long Thread Performance

Goal: finish conversation UI parity in the right order: keep current UI fixes
stable, then add CLI-equivalent conversation controls, then optimize long
threads without breaking search or browser find behavior.

## Current Baseline

- Transport is WebSocket JSON-RPC through Dioxus server functions.
- Live response rendering still uses bounded `thread/read` polling after
  `turn/start`; it is not browser SSE.
- Sidebar now has New chat, project grouping, thread actions menu, max 5 visible
  rows per project, and Show more.
- `localStorage` currently caches `codex-fast-ui.conversations`, which is the
  thread summary list only. Full thread bodies are not cached yet.
- `thread/read` currently requests `includeTurns: true` and renders the full
  thread in one pass.

## Tests To Keep As Acceptance

- Rust: selection state, stale payload rejection, new-chat submit protection,
  rate-limit/offline error classification, sidebar grouping/windowing.
- `scripts/e2e/live-submit-refresh.sh`: New chat, rapid switching, switching plus prompting, autoscroll,
  streaming/polling visibility, many sidebar rows, Show more.
- Browser E2E must stay quiet: write fake-server, UI, and agent-browser output to
  `.agents/artifacts/0063-live-submit-refresh-e2e/`; print only pass/fail and
  artifact path on failure.

## CLI Features Missing Or Partial

Found in `~/stuff/codex` via CMM:

- Slash commands:
  `model`, `ide`, `permissions`, `keymap`, `vim`, `setup-default-sandbox`,
  `sandbox-add-read-dir`, `experimental`, `approve`, `memories`, `skills`,
  `import`, `hooks`, `review`, `rename`, `new`, `archive`, `delete`, `resume`,
  `fork`, `app`, `init`, `compact`, `plan`, `goal`, `agent`, `subagents`,
  `side`, `btw`, `copy`, `raw`, `diff`, `mention`, `status`, `usage`,
  `debug-config`, `title`, `statusline`, `theme`, `pets`, `mcp`, `apps`,
  `plugins`, `logout`, `quit`, `exit`, `feedback`, `rollout`, `ps`, `stop`,
  `clear`, `personality`, `test-approval`.
- Slash command behavior:
  popup filtering, aliases, inline args, local recall for unavailable commands,
  disabled commands while a task is running, side-conversation visibility, and
  queued command dispatch after active turns.
- Prompt history search:
  reverse/forward search, case-insensitive matches, highlighted ranges,
  original draft restore on Esc/Ctrl-C, paste flush before snapshot, and
  image/mention restoration.
- Running turn controls:
  `turn/interrupt`, active-turn race handling, pending approval cleanup, and
  cancel/edit prompt restore.
- Steering:
  `turn/steer`, pending steer previews, queued steers during streaming,
  rejected steer recovery, active-turn requirement, oversized input rejection,
  and context-only input rejection.
- Thread management:
  `thread/archive`, `thread/delete`, `thread/fork`, `thread/resume`,
  `thread/name/set`, `thread/goal/*`, `thread/settings/update`,
  `thread/backgroundTerminals/*`, `thread/rollback`, `thread/search`,
  `thread/turns/list`, and `thread/items/list`.
- Sidebar/search:
  `thread/list` supports cursor, limit, sort key/direction, provider filters,
  source kind filters, archived flag, cwd filter, state-db-only mode,
  `searchTerm`, parent thread, and ancestor thread. Current UI only uses
  archived=false, cursor, limit, modelProviders=null, sortKey=updated_at.
- Attachments and mentions:
  local/remote images, placeholder mapping, delete/relabel behavior, mention
  bindings, and history restore with images.
- Status and usage:
  token/context usage from runtime updates, usage/rate-limit warnings,
  workspace credits and owner/member nudge states.
- Diff/review:
  richer diff blocks, review mode banners, syntax-highlighted diff snapshots,
  current changes/default review state.
- Pending requests:
  request_user_input countdowns, auto-resolution, snooze on interaction, file
  change approvals, command approvals, MCP elicitation, and no-prompt
  auto-approval policy.

## Porting Targets From CLI Tests

Port as Rust data/state tests first:

- slash command catalog, filtering, aliases, inline arg preservation, disabled
  during active turn, side-conversation visibility
- prompt history search matcher and draft restore logic
- thread/list params for search/cwd/archive/page filters
- `turn/interrupt` and `turn/steer` request payloads and rejection handling
- pending request auto-response policy and auto-resolution timing
- usage/rate-limit message classification
- local image and mention payload preservation

Use SSR snapshots for:

- slash command popup
- pending steer preview
- pending request cards
- diff/review blocks
- status/usage cards
- attachment chips and image placeholders

Keep browser E2E small for:

- New chat submit
- switching and prompting
- rapid switching
- autoscroll
- live streaming/polling visibility
- sidebar Show more and actions menu

## Long Thread Performance Investigation

Options:

1. Full thread cache in localStorage/IndexedDB
   - Cache latest `thread/read` payload per thread with updated timestamp.
   - Render cached body instantly on switch, then delta-refresh from app-server.
   - Risk: localStorage is small; use IndexedDB for large threads.

2. Protocol paging
   - Use existing `thread/turns/list` and `thread/items/list` instead of one
     full `thread/read` for very long threads.
   - Load newest page first, then older pages on upward scroll.
   - Keep `thread/read` for metadata, active turn status, and short threads.

3. Virtual list
   - Virtualize turn rows when a thread exceeds a threshold.
   - Preserve stable row heights where possible; measure dynamic rows after
     render.
   - Browser Ctrl+F only finds mounted DOM, so native Ctrl+F becomes incomplete.
     If we virtualize, add in-app thread search backed by `thread/search` or
     local indexed text.

4. Hybrid recommended path
   - First: cache full thread payloads in IndexedDB and render cached latest
     version instantly on switch.
   - Second: switch long threads to newest-page-first loading using
     `thread/turns/list`.
   - Third: add virtualization only after in-app search exists, because browser
     Ctrl+F will not cover unmounted rows.

## Implementation Order

1. Stabilize current UI fixes and regression tests.
2. Add app-server request wrappers for thread archive/search and turn
   interrupt/steer, with Rust payload tests.
3. Add sidebar search using `thread/list.searchTerm` before adding global
   conversation content search.
4. Add slash command parser/catalog and popup state, porting CLI tests for
   filtering and command availability.
5. Add cancel/interrupt button and active turn id tracking.
6. Add steer mode while a turn is running.
7. Add thread body cache in IndexedDB and instant cached render on switch.
8. Evaluate `thread/turns/list` paging with a synthetic long-thread fake server.
9. Add in-app thread search, then consider virtualization.

## Open Questions

- Whether Desktop parity requires the exact CLI slash command list or a smaller
  Desktop-first subset.
- Whether thread body cache should be shared between web and native Blitz
  targets or kept browser-only first.
- Whether Ctrl+F must remain native browser find for all mounted text, or can be
  superseded by in-app search for virtualized long threads.
