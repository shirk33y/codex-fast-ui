# Desktop-readable bundle analysis

## Validation
- `0110-validate-desktop-reverse-engineering.sh` passed on the copied desktop bundle: `syntax-ok: 4/4`, `relative-imports-ok: 68/68`, `export-checks-ok: 777/777`.
- One generated dependency was skipped for export checking because the parser hit non-module bundle data at `app-initial~app-main~worktree-init-v2-page~remote-conversation-page~new-thread-panel-page~o~kg2pu5rs-N3llppXI.js:96184`.

## Desktop logic discovered
- `thread-user-message-navigation-rail-DP1Of3Tk.js` renders a floating user-message rail with per-turn previews, heartbeat icon handling, condensed empty-content fallback, and tooltip previews that include truncated markdown plus hidden output counts.
- `queued-message-list-B8Ie-nMz.js` keeps a live reorderable queue, inserts an interruption banner with `Resume`, and derives message rows from queued text plus attachment metadata.
- `thread-app-shell-chrome-CEI45G4c.js` carries the conversation chrome for thread tabs, right/bottom panel tabs, artifact labels, and scroll-to-bottom/tab visibility helpers; it is richer than a plain chat shell.
- `local-conversation-thread-BvhTyO40.js` is the local thread entry point for the conversation page and is wired to the navigation rail / shell chrome split rather than a single monolith.

## Fast-ui parity gaps
- `src/components/shell.rs` has the core conversation layout, but no user-message navigation rail equivalent, no queued-message surface, and no thread chrome/tab strip matching the desktop shell split.
- `src/components/sidebar.rs` has project grouping, collapse/page controls, search, and a thread menu, but not the desktop-style richer thread chrome or the floating conversation navigation that desktop uses to jump between user turns.
- `src/components/composer.rs` covers prompt entry, model/effort selection, attachments, and send state, but there is no desktop-like queue management or interrupt/resume composition flow.
- `src/render/lifecycle.rs` matches the desktop status-divider shape, but fast-ui still only uses it for lifecycle/status rows; desktop appears to use the same visual pattern more broadly across turn and queue state.
- `src/components/shell.rs` has header status normalization and pending-request cards, but desktop’s shell bundle suggests more explicit separation between thread chrome, turn navigation, and bottom-panel controls.

## Parent verification addendum
- CMM project indexed for this artifact:
  `var-home-shirk3y-work-codex-fast-ui-.agents-artifacts-0108-desktop-reverse-engineering`.
- `QueuedMessageList` is not just a visual list. It wires queued-message IDs into reorder props, renders `Queue paused because you interrupted` plus `Resume`, and exposes edit/delete/send-now/queueing-change callbacks per row. It also summarizes browser/design tweak/diff/image/pasted/selected-text attachments into the queued row label.
- `ThreadUserMessageNavigationRail` is a full floating turn navigator. It tracks visible user-message units with `IntersectionObserver`, observes portal/scroll geometry with `ResizeObserver` and `MutationObserver`, supports pointer scrubbing across rail markers, then uses `scrollIntoView` plus a reveal callback when the target turn is not mounted.
- `ThreadBottomPanel` and `ThreadAppShellChrome` show desktop treats conversation chrome as separate from message rendering: bottom panel tabs, terminal toggle, review/right panel, local side panel, and file-tree/review actions are registered as shell commands.
- `thread-overflow-menu-sWCLw7OA.js` contains a richer action model than fast-ui currently exposes: pin/unpin, rename, archive with heartbeat-automation confirmation, copy working directory/session/app link/conversation markdown, fork into local/worktree, open side chat, add heartbeat automation, and open thread in a new window.
- The most actionable missing behavior for fast-ui is queue/interruption semantics around composer input. It overlaps with previously requested stop/steer/multiple temporary prompts and is likely a better next port than another cosmetic status pass.

## Queries used
- CMM: `search_graph -p var-home-shirk3y-work-codex-fast-ui -q 'conversation sidebar composer status divider thread rendering' --limit 12`
- CMM: `search_code -p var-home-shirk3y-work-codex-fast-ui -q 'composer sidebar conversation status divider thread' --limit 12`
- CMM: `search_graph -p var-home-shirk3y-work-codex-fast-ui -q 'thread app shell chrome queued message list navigation rail local conversation thread' --limit 20`
- Repo search: `rg -n "visible_header_thread_status|thread_status_label|status_divider|composer|sidebar_thread_window|show more|show less|queue|queued|attachment|new chat|search chats" src/components src/render src/app_server.rs`

## Next desktop reverse-engineering targets
- `thread-app-shell-chrome-BakkmpDO.js` and the adjacent `thread-overflow-menu-sWCLw7OA.js` for the conversation-thread action model.
- The non-renamed `app-initial~...remote-conversation-page...js` chunks that likely own panel switching, thread tab orchestration, and pending-request flow.
- Any desktop bundle code that wires the user-message rail to thread scrolling and selection, because that is the clearest missing interaction in fast-ui.
- The queue/edit path behind `QueuedMessageList` to see whether desktop supports reorder, pause, resume, and send-now semantics beyond the current composer.
- The stream role/product-event path around `CodexAppTurnStatus`, `CodexAppTurnEvent`, `CodexTurnCompleted`, `getStreamRole`, `onFetchStreamEvent`, and `onFetchStreamComplete`; status parity and chunk-level streaming should be verified against this path rather than only against DOM screenshots.
