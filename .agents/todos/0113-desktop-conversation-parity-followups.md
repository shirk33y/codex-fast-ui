# Desktop conversation parity followups

## Context
- Readable desktop bundle artifact: `.agents/artifacts/0108-desktop-reverse-engineering/`.
- Analysis report: `.agents/plans/0112-desktop-readable-bundle-analysis.md`.
- CMM project: `var-home-shirk3y-work-codex-fast-ui-.agents-artifacts-0108-desktop-reverse-engineering`.

## Work items
- Reverse-engineer and port queued-message/interruption semantics from `QueuedMessageList`: edit, delete, send now, reorder, queue enablement, pause after interruption, and resume interrupted queue.
- Reverse-engineer desktop composer draft persistence around queued messages and attachments, then map it to fast-ui temporary new-chat drafts and multiple unsent prompts.
- Reverse-engineer thread overflow actions from `thread-overflow-menu-sWCLw7OA.js`: pin, archive confirmation, rename, copy actions, fork, side chat, heartbeat automation, and open in new window. Port only actions that exist in the app-server/web contract first.
- Reverse-engineer `ThreadUserMessageNavigationRail` enough to add tests for user-turn navigation, scroll restoration, and switching away/back during an active or completed stream.
- Reverse-engineer stream role/product-event handling around `CodexAppTurnStatus`, `CodexAppTurnEvent`, `CodexTurnCompleted`, `getStreamRole`, `onFetchStreamEvent`, and `onFetchStreamComplete`; use it to close the remaining status and chunk-level streaming gaps.
- Add regression tests for each ported behavior before UI polish: queue pause/resume, stop/steer interaction, attachment summaries, pin/archive menu actions, and turn navigation during streaming.
