# Handoff: codex-fast-ui conversation parity

## Goal

Continue `codex-fast-ui` conversation UI parity against upstream Codex
TUI/Desktop/app-server with Rust-first regression coverage. Progress is now
measured by `.agents/scripts/0149-conversation-parity-semantic-score.mjs`.

## Current State

- Main plan: `.agents/plans/0116-conversation-parity-test-design.md`.
- Supporting coverage map: `.agents/plans/0122-rust-first-conversation-coverage-map.md`.
- Normal streaming must be realtime from app-server WebSocket notifications.
  Repeated `thread/read` polling is not acceptable as the steady-state streaming
  mechanism.
- Browser E2E should wait until the Rust/protocol coverage is in place.
- Real app-server capture already showed small deltas arriving from backend; if
  UI batches text, suspect client/render propagation first.
- Latest scorer result: `100.0%` in-scope semantic progress and `97.6%` mapped
  parity progress. The only remaining ignored mapped debt is `file_change_diff`
  Desktop/browser comparison. The scorer reports this as an explicit approval
  gate.
- Scorer review fixes are applied: nested metadata comparison is stable across
  key order, approval gates are detected across all rule rows, and evidence
  counters are labeled as evidence metadata rather than generated render proof.
- `README.md` now lists suggested project rename alternatives: `ubercodex` and
  `codey`.

## Fresh Plan Review Fixes Applied

- Removed stale "collab/subagent first" implementation guidance from `0116`.
- Marked `.agents/artifacts/0144...` and `0145...` as optional local research
  only because `.agents/artifacts/` is gitignored.
- Split `task_started` from `turn/started`: `task_started` is a visible-content
  no-op and must not create a synthetic turn by itself.
- Clarified Phase 1 tool scope: only fixture-backed summary rows are in scope;
  progress/detail/output rows remain counted debt.
- Required `status`, `phase`, `ignore_reason`, and `next_scope` in the semantic
  rule manifest for auditable exclusions.
- Replaced negative coverage scoring with explicit `matched_weight`,
  `partial_weight`, `missing_weight`, and `ignored_weight`.

## Next Work Batch

1. Keep the scorer green while making any further parity changes.
   - Run `node .agents/scripts/0149-conversation-parity-semantic-score.mjs --fail-on-missing`.
   - Run `node .agents/scripts/0149-conversation-parity-semantic-score.mjs --self-test` after changing the scorer itself.
   - Use `node .agents/scripts/0149-conversation-parity-semantic-score.mjs --fail-on-approval-gates` when the desired behavior is to stop on approval-gated Desktop/browser debt.
   - Current expected result is 21 matched, 0 missing, 1 ignored.
   - Expected route guidance should mention the `file_change_diff` approval
     gate, not a normal Rust-only next task.

2. Decide whether to spend the remaining Phase 1 debt on Desktop/browser
   comparison.
   - Remaining debt: `file_change_diff` exact Desktop spacing plus Undo/Review
     interaction.
   - This requires explicit user approval for browser/E2E/app-browser capture.
   - Before running capture, use
     `.agents/scripts/0150-file-change-diff-capture-compare.mjs --plan` to show
     the gated workflow. After capture, compare the two DOM dumps with the same
     script.

3. Add more Rust protocol coverage only when a new real capture or upstream
   parity review exposes a concrete missing case.
   - Do not add broad polling or steady-state `thread/read` fallback.

4. Only after approval, run/extend browser E2E.
   - Use `scripts/e2e/live-submit-refresh.sh`.
   - Do not use the interactive port `10000` for tests.

## Scope Rules

- Phase 1 in scope: user blocks, assistant markdown, assistant fenced code as
  normal message content, warnings/errors, review/thread replay ordering,
  fixture-backed search/tool summary rows, reasoning status, bounded/full
  command output, MCP summary/detail text, file-change summary, and diff hunk
  preservation.
- Phase 1 debt: exact Desktop file-change diff spacing plus Undo/Review
  interaction, exact terminal color palette, and browser scroll/cadence
  behavior.
- Code fences inside assistant markdown are normal content and should not become
  collapsible tool blocks.
- Tool-call result blocks may later be bounded/collapsible like Windsurf or
  opencode, but that is not Phase 1.

## Important Files

- `AGENTS.md`: project rules. Read first. It requires CMM before code search,
  minimal tool calls, Rust-first coverage, no tests on port `10000`, and
  realtime streaming only.
- `.agents/plans/0116-conversation-parity-test-design.md`: primary strategy.
- `.agents/plans/0122-rust-first-conversation-coverage-map.md`: Rust-first
  coverage tracking.
- `.agents/todos/0113-desktop-conversation-parity-followups.md`: remaining
  UI parity follow-ups.
- `.agents/todos/0140-hide-or-implement-low-value-streaming-messages.md`:
  cleanup for placeholder/status messages.

## Useful Command Patterns

```sh
git status --short
```

```sh
~/.local/bin/-cmm index_repository --repo_path "$PWD"
~/.local/bin/-cmm search_graph -p var-home-shirk3y-work-codex-fast-ui -q "streaming reducer"
```

```sh
cargo test -- --quiet
```

```sh
cargo clippy --all-targets -- -D warnings
```

```sh
scripts/e2e/live-submit-refresh.sh
```

## Suggested Skills

- `source-command-handoff`: update this handoff if the next thread changes the
  strategy or finishes a major slice.
- `agent-browser`: only for final browser smoke/debug, not as the first
  regression boundary.
- `simplify`: use after larger Rust test/scorer edits if the implementation
  gets noisy.

## Cautions

- Do not run `scripts/dev.sh` unless the user asks or explicitly allows it.
- Do not put browser/E2E back into pre-commit while parity work is still moving.
- Do not depend on untracked `.agents/artifacts/0144...` or `0145...`; promote
  useful taxonomy into committed docs/scripts first.
- Do not revive polling as the normal streaming solution. One-shot snapshot
  recovery after reconnect is acceptable; repeated polling is not.
