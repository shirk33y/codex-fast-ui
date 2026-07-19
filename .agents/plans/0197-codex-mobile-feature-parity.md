# Plan: codex-mobile functional parity and mobile hardening

Date: 2026-07-19
Reference snapshot: `friuns2/codex-mobile@fac2291b0e606c869d4760f56c0f49172214cb79`

## Goal

Reach or exceed codex-mobile's useful user-facing functionality while keeping
codex-fast-ui's Rust/Dioxus architecture, real app-server streaming, Desktop
rendering parity, and stricter safety boundaries.

This is a behavior-parity project, not a source port. Reproduce contracts and
regression coverage after tracing the upstream logic. Do not copy Vue or
TypeScript implementation.

## Audit result

The audit covered all current codex-mobile Vue surfaces, their emitted actions,
the supporting composables/API/server paths found by CMM, the 53 source
components, and the 233 scenario notes under `tests/`. The comparison also
covered codex-fast-ui shell, sidebar, composer, message/tool rendering,
app-server bridge, pending requests, review lifecycle, mobile E2E boundaries,
and the existing `.agents` roadmap.

Two requested examples need precise treatment:

- **Goal badge** is not a visible codex-mobile feature in the audited snapshot.
  codex-fast-ui already receives, mutates, and tests thread goal state, but does
  not expose it. This is the cheapest high-value improvement beyond parity.
- **Slash commands** are not a literal slash-triggered palette upstream.
  codex-mobile has saved prompts inside a searchable Skills/Prompts selector.
  Build the stronger contract: saved prompts plus a keyboard `/` palette.

Already present in codex-fast-ui and not parity gaps:

- responsive sidebar drawer/backdrop, thread search and project grouping;
- rename, archive, move/drag, new chat, and per-project expansion;
- text, image/file attachment, paste/drop, model search/recent models,
  reasoning effort, context meter, send/stop;
- streamed assistant/tool/terminal-output rendering, worked duration, MCP,
  file diffs, pending requests, and connection/offline state;
- mobile navigation, popup geometry, attachment, autoscroll, and visual E2E
  coverage.

## Priority model

- **P0**: daily-flow value, removes a current dead end, or unlocks later work.
- **P1**: major power-user/mobile capability with clear repeated value.
- **P2**: useful breadth after the core interaction model is complete.
- **P3**: niche, provider-specific, or high-risk surface; implement only with a
  concrete product need.

Within a priority, order is implementation order.

## P0 — core interaction parity

### 1. Visible thread goal badge and controls

Why first: goal get/set/clear and live update/clear events already exist in the
app-server/state layer. The missing work is primarily presentation and command
wiring.

Deliver:

- compact header/composer badge with full goal text on activation;
- set, edit, and clear actions with optimistic-state rollback on RPC failure;
- live synchronization when another client changes or clears the goal;
- mobile layout that never crowds title, status, or composer controls.

Regression coverage:

- initial `thread/goal/get`, live update, live clear, RPC failure rollback;
- stale response cannot overwrite a newer live event;
- long/unbroken goal text remains tappable and viewport-bounded.

### 2. Saved prompts and true slash-command palette

Match codex-mobile's prompt persistence and searchable selector, then exceed it
with `/` activation in the composer.

Deliver:

- saved-prompt list/create/edit/delete with stable IDs;
- searchable Prompts section alongside Skills;
- `/` opens a keyboard-navigable command palette at a valid token boundary;
- prompt insertion preserves surrounding draft text and caret;
- explicit built-ins only for commands backed by real app-server behavior;
- touch-friendly full-width sheet on narrow viewports.

Do not call the current codex-mobile selector a slash-command implementation.

Regression coverage:

- `/` inside URLs, code, or mid-token does not spuriously open;
- Escape/backdrop closes without losing draft or IME composition;
- deletion while selected removes stale chips safely;
- duplicate names remain distinguishable by stable identity.

### 3. Persistent Steer/Queue mode and queued-message manager

codex-fast-ui can route an active submission as a queued follow-up, but lacks
the complete visible/persistent workflow.

Deliver:

- composer mode toggle with Queue as the conservative default during a turn;
- persistent backend queue state, not browser-only optimistic rows;
- queued list with edit, delete, drag/touch reorder, and Send now/Steer;
- explicit states for pending, submitted, drained, rejected, and interrupted;
- reconcile backend-drained queues after reconnect and thread switch;
- integrate, rather than duplicate, `.agents/todos/0175-autosteer-turn-timebox.md`.

Trace upstream before implementation:

- `processQueuedMessages`, queue-state normalization, scheduled refresh;
- `removeQueuedMessage`, `reorderQueuedMessage`, `steerQueuedMessage`;
- realtime-versus-poll reconciliation and persisted idle recovery.

Regression coverage must include codex-mobile's queue scenarios: persisted idle
recovery, backend-drained refresh, reorder, Queue default, turn-completes-before-
submit, and reconnect deduplication.

### 4. Older-message pagination and bounded conversation rendering

Deliver:

- visible Load earlier sentinel with loading/error/retry states;
- use app-server pagination/cursor semantics rather than slicing a full thread;
- preserve scroll anchor when prepending history;
- bounded/windowed DOM rendering for long threads without breaking live tail,
  file diffs, or message actions;
- merge with `.agents/plans/0167-long-conversations-performance.md`; that plan
  remains authoritative for measured performance thresholds.

Regression coverage:

- no duplicate/missing turn at page boundaries;
- prepend preserves the exact visible anchor;
- thread switch and back/forward retain the selected thread and bottom policy;
- live events arriving during pagination merge in causal order.

### 5. Composer fullscreen and mobile viewport contract

Deliver fullscreen expand/minimize early because it is isolated, useful for
long prompts, and foundational for the keyboard work.

Deliver:

- fullscreen composer preserving draft, selection, attachments, model, and mode;
- `100dvh` plus VisualViewport fallback and safe-area padding;
- no initial mobile autofocus/keyboard pop;
- menus and sheets reposition inside the visible keyboard-reduced viewport;
- one vertical page scroller; no nested scroll trap between chat and composer;
- orientation/resize preserves draft, caret, selected thread, and scroll policy.

The full PWA, offline, push, icon, and physical-device matrix remains in
`.agents/plans/0176-v0.2.0-mobile-pwa-push.md` and must not be reimplemented in
this plan.

### 6. `@` file mentions and safe file-result navigation

Deliver:

- debounced, cancellable project-relative file search;
- caret-anchored `@` suggestions with keyboard/touch selection;
- file-type/source badges and no-results/error states;
- safe relative paths only; never allow repository escape;
- sent mentions remain ordinary text unless the app-server supports richer
  typed input for the active version.

Trace upstream `searchComposerFiles` request, server validation, result limits,
and stale-query behavior. Add tests for spaces, Unicode, symlinks, traversal,
fast query replacement, and project switches.

### 7. Plan/Fast mode controls with explicit capability detection

Deliver:

- Plan mode scoped per new turn, not accidentally sticky across unrelated
  threads;
- implement-plan action for completed plan cards;
- Fast mode only when the selected provider/model advertises support;
- visible current mode in compact and fullscreen composer;
- unsupported modes disappear or explain why they are unavailable.

Regression coverage: new-thread persistence, Plan then Default in one thread,
thread switching, provider/model switching, and stale capability responses.

## P1 — power-user and mobile parity

### 8. Message actions and turn recovery

Deliver:

- message-level copy with success feedback;
- edit a user message by restoring it to the composer through a safe rollback
  contract;
- fork/copy chat from an assistant response;
- per-turn file-change Undo/Redo only after exact change identity is proven;
- automation attribution and skill chips on sent messages;
- image lightbox and safe file-link menu: browse, copy path, edit where supported.

Never infer rollback by visual turn index. Trace exact upstream turn/change IDs,
missing-metadata fallbacks, git initialization, and apply-patch undo behavior.

### 9. Actionable Review pane

The current lifecycle-style review display is not a workspace review tool.

Deliver:

- workspace/base-branch/branch comparison;
- changed-file tree and lazy diff loading;
- staged/unstaged/all scopes;
- stage/unstage/revert file, hunk, and all actions with confirmations;
- commit summary and branch comparison;
- desktop split pane plus mobile file sheet;
- Git-unavailable and repository-init states.

All mutating operations need exact repository root checks, conflict/error
surfaces, and focused git integration tests in disposable repositories.

### 10. Git branch/worktree header

Deliver:

- current branch, detached state, dirty indicator;
- branch search/checkout and recent branches;
- worktree Local/New worktree selector for new chats;
- commit search/detail/file list and copy SHA;
- reset only behind explicit confirmation and exact-ref validation;
- hide Git controls cleanly for non-Git folders.

Reuse the Review data model instead of creating a second git-state cache.

### 11. Interactive terminal with mobile-safe controls

Current command output cards are not an interactive terminal.

Deliver:

- server-owned PTY sessions with open/write/resize/close lifecycle;
- multiple tabs, new/hide/close, reconnect/error state;
- package/project quick commands plus MRU commands;
- touch-safe tab bar and keyboard resize behavior;
- output bounds/backpressure and redaction; no unbounded browser buffer;
- no shell string concatenation for structured quick commands.

Trace upstream `terminalManager` and its tests for spawn, cwd validation, resize,
write, kill, missing process, cleanup, and concurrent sessions before selecting
the Rust abstraction.

### 12. Mobile attachments: folders, camera, and resilient transfer

Deliver:

- folder picker with file count/progress/cancel and bounded upload limits;
- camera capture via a dedicated mobile input;
- clear image/file/folder chips and removal while uploading;
- retain existing paste/drop behavior and Firefox regression coverage;
- foreground/background recovery and duplicate-upload prevention;
- explicit unsupported-state UI on browsers without directory selection.

Do not ZIP/import arbitrary paths as a shortcut. Validate relative paths,
symlinks, total bytes, file count, MIME, and cancellation server-side.

### 13. Dictation

Deliver:

- press-and-hold and optional click-to-toggle recording;
- waveform, elapsed time, cancel, transcription-in-progress, and error states;
- language and auto-send preferences;
- permission-denied/unsupported explanations;
- stop tracks and abort transcription on navigation/unmount;
- never auto-send partial or failed transcription.

Trace upstream `useDictation` cleanup/cancel/transcription state machine and its
Whisper bridge tests before selecting browser or server transcription.

### 14. Skills and prompts in the composer

Deliver:

- searchable multi-select scoped to active thread `cwd`;
- installed/disabled/source badges;
- selected skill chips that open `SKILL.md` and remain visible on sent messages;
- session recovery without duplicate skill placement;
- detailed load errors rather than silently omitting broken skills.

Keep prompt persistence from item 2 in the same selector while preserving
distinct prompt/skill identities.

### 15. Mobile PWA/install/update/push completion

Execute `.agents/plans/0176-v0.2.0-mobile-pwa-push.md` after the core viewport
contract in item 5.

Parity subset confirmed in codex-mobile:

- production service-worker registration;
- manifest, Apple mobile-web-app metadata, standalone display;
- regular, Apple touch, and maskable icons;
- network-first navigation/scripts/styles, cached static shell, API bypasses.

Do not copy its service worker blindly. Its unconditional `skipWaiting()` and
`clients.claim()` can replace assets during an active turn; the existing 0176
plan's visible update prompt is safer. Push remains an intentional
codex-fast-ui extension, not codex-mobile parity.

## P2 — breadth parity

### 16. Skills Hub

- installed/disabled cards and detail modal;
- browse files, enable/disable, install/uninstall;
- registry search;
- optional GitHub/device login and explicit pull/push/startup-sync state;
- conflict, partial-sync, and mixed local/remote edit tests before enabling
  writes.

### 17. Accounts and rate-limit status

- active account selector, refresh, login callback, switch, remove;
- quota cards with stale/loading/error states and background refresh;
- account switch must invalidate provider/model/worktree caches atomically;
- never expose tokens in browser state, logs, feedback, or screenshots.

### 18. Automations

- list/detail/empty/error states and active/paused status;
- create/edit/delete/run-now;
- target project/chat, name, prompt, daily/every/custom schedule;
- sidebar project/thread automation badges and sent-via-automation attribution;
- small-viewport editor scroll and action-row contrast;
- heartbeat/reconnect deduplication, missed-run semantics, timezone/DST, and
  idempotent run tests before shipping.

### 19. Project and worktree lifecycle

- searchable folder picker and editable current path;
- create project, clone Git repository, import/export ZIP;
- active-project-preserving New thread action;
- worktree creation with searchable base branch;
- pinned/projectless sections, project pinning and recency sort;
- copy chat/path and project-scoped thread actions;
- touch-friendly mobile move mode instead of drag-only reordering.

ZIP import/export requires traversal, symlink, size/count, overwrite, secret,
and cancellation tests. Clone/create need partial-failure cleanup.

### 20. Settings surface

- send with Enter versus modifier;
- Queue/Steer default;
- system/dark/light appearance;
- UI language and chat width;
- dictation preferences;
- provider/model endpoint configuration only where codex-fast-ui owns that
  concern;
- context/build/version diagnostics.

Keep secrets server-side. Do not reproduce upstream's provider key forms unless
there is a secure storage and redaction design.

### 21. Sidebar and conversation controls

- desktop sidebar collapse and persisted resize;
- pinned section;
- worktree, automation, and pending-request row indicators;
- message-type visibility menu with Show all/Hide all and counts;
- preserve sidebar scroll across collapse and thread refresh;
- jump-to-latest remains browser-owned and unaffected by unrelated Dioxus
  rerenders.

## P3 — optional integrations

Implement only after an explicit product decision:

- plugins/apps directory and app authentication;
- Composio connector installation/login/tool previews;
- MCP directory management beyond current rendered MCP activity;
- custom provider/OpenRouter/OpenCode Zen configuration;
- Telegram bridge and settings;
- API-method inspector/developer panel;
- first-launch promotional card.

These carry more security, support, and maintenance cost than core Codex UI
value. They are not release blockers for practical functional parity.

## Mandatory trace-before-port workflow

Every numbered item above begins with an evidence note in `.agents/plans/` or
its implementation PR description. No UI implementation starts from component
screenshots alone.

For each behavior:

1. Lock the upstream commit and use CMM first.
2. Trace the complete upstream path:
   UI event/prop/emit → composable/store state → gateway/API request → server or
   app-server method → persistence/reconnect path → rendered result.
3. Read the directly relevant codex-mobile executable tests and scenario notes.
   Scenario notes are leads, not proof; verify current source backs them.
4. Record invariants, race cases, validation, cleanup, and known historical bugs.
5. Map the behavior to the real current Codex app-server/TUI/Desktop contract.
   Prefer native RPC/events; do not reproduce upstream polling or proxy layers
   when the app-server already supplies streaming state.
6. Define the smallest Rust state machine and protocol seam before Dioxus UI.
7. Write the regression test first or in the same patch, using fake app-server
   and disposable repositories/filesystems. Never use the live user database.
8. Implement UI, then verify unit/protocol coverage. Ask before browser/E2E.
9. Capture browser/mobile evidence only after the lower-level contract passes.
10. Re-index codex-fast-ui with CMM after structural refactors.

Required upstream test families by workstream:

| Workstream | codex-mobile evidence to read before design |
|---|---|
| Queue/steer | `backend-drained-queue-ui-refresh`, `backend-persisted-queued-messages-and-drag-reorder`, `persisted-idle-queue-recovery`, `queue-mode-is-default` |
| Composer/modes | `composer-expands-long-drafts-to-full-screen`, `composer-mode-scoping-and-fast-mode-support`, Plan/Default/new-thread cases |
| Streaming/stop | first-user-message, live-thinking/stop, stop-without-turn-id, loading/reconnect cases |
| Attachments/files | paste/drop, visible attachment chips, local image rewrite, file-link parsing/context menu |
| Long threads | `lazy-message-rendering-windowed-conversation` plus the entire `thread-loading-state` family |
| Git/review | header dropdown, per-turn lazy diff, rollback exact lookup, apply-patch undo, non-Git controls, worktree persistence |
| Skills | composer prompt/skill, session recovery, scoped cwd, sync conflict/idempotency, detailed errors |
| Terminal/layout | `terminalManager.test.ts`, terminal reconnect/layout cases, sidebar scroll/collapse, chat width |
| Accounts/providers | stale quota recovery, account switch, provider/model isolation, auth/token redaction |
| Automations | project automations, heartbeat, small viewport editor, dark action row |
| Mobile/PWA | mobile move mode and layout scenarios plus our stricter 0176 device/service-worker matrix |

## Mobile verification matrix

Automated component/protocol coverage comes first. Browser E2E still requires
explicit user approval under repository policy.

Minimum viewport/browser scenarios:

| Surface | Required scenarios |
|---|---|
| Shell/sidebar | 320 px, 375 px, tablet; open, backdrop close, reopen; pin/move; scroll preserved |
| Composer | keyboard open/close, orientation, fullscreen, IME, long draft, all menus, safe areas |
| Attachments | camera, picker, folder, paste/drop, progress/cancel, foreground/background |
| Conversation | live stream while reading history, prepend older, jump latest, lightbox, long token/path |
| Diff/review | mobile file sheet, bounds and `elementFromPoint`, stage/revert confirmation |
| Terminal | virtual keyboard resize, tab overflow, reconnect, large output backpressure |
| Automations/settings | small-height scroll, sticky actions, select sheets, no hidden destructive action |
| PWA | install, standalone relaunch, offline shell, version update during idle/active turn, push tap |

Physical-device release gate:

- current iPhone Safari installed to Home Screen;
- current Android Chrome installed PWA;
- Android Firefox web mode for attachment/keyboard regressions;
- record OS/browser versions and artifacts;
- no action target smaller than the established mobile touch contract;
- no horizontal overflow, clipped sheet, hidden composer action, forced
  autoscroll, or lost draft across the matrix.

## Delivery slices

Keep changes reviewable and dependency-ordered:

1. Goal badge/control.
2. Saved prompts and `/` palette.
3. Queue/Steer persistence and queue manager.
4. History pagination/windowing integration.
5. Fullscreen composer and mobile viewport foundation.
6. `@` files, Plan/Fast capability controls.
7. Message recovery actions.
8. Review plus shared Git state; then branch/worktree header.
9. Interactive terminal.
10. Mobile folder/camera attachments and dictation.
11. Skills composer integration, then Skills Hub.
12. PWA/push execution from 0176.
13. Accounts/rate limits and automations.
14. Project lifecycle, settings, sidebar breadth.
15. Optional integrations only by explicit decision.

Each slice includes docs, regression tests, protocol/error states, and mobile
geometry where applicable. Split destructive Git/file operations from visual
UI patches. Do not combine service-worker caching, app-server event mapping,
and broad visual changes in one review.

## Release gates

- P0 and P1 complete with no placeholder controls.
- Every shipped behavior has a traced app-server contract and regression test.
- Full relevant Rust suite passes; browser/E2E only after approval.
- Desktop rendering parity remains intact for conversation blocks.
- Mobile matrix passes with no lost drafts, hidden actions, or forced scroll.
- No test touched the live user database or normal browser profile.
- No polling substitute for live app-server streaming.
- Destructive file/Git/project actions use exact validated targets and visible
  confirmation/recovery behavior.
- P2 omissions are explicitly documented; P3 is not required for the first
  practical parity release.

## Upstream evidence map

Pinned source entry points:

- [composer](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/content/ThreadComposer.vue)
- [conversation](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/content/ThreadConversation.vue)
- [queue UI](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/content/QueuedMessages.vue)
- [desktop state and queue logic](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/composables/useDesktopState.ts)
- [gateway](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/api/codexGateway.ts)
- [review](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/content/ReviewPane.vue)
- [Git header](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/content/HeaderGitBranchDropdown.vue)
- [terminal UI](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/content/ThreadTerminalPanel.vue)
- [terminal manager](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/server/terminalManager.ts)
- [skills hub](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/content/SkillsHub.vue)
- [directory hub](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/content/DirectoryHub.vue)
- [automations](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/content/AutomationsPanel.vue)
- [sidebar tree](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/sidebar/SidebarThreadTree.vue)
- [mobile breakpoint logic](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/composables/useMobile.ts)
- [responsive drawer/layout](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/components/layout/DesktopLayout.vue)
- [dictation state machine](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/src/composables/useDictation.ts)
- [service worker](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/public/sw.js)
- [manifest](https://github.com/friuns2/codex-mobile/blob/fac2291b0e606c869d4760f56c0f49172214cb79/public/manifest.webmanifest)

Before implementing any slice, narrow these entry points to exact symbols and
line-number permalinks in that slice's evidence note.

