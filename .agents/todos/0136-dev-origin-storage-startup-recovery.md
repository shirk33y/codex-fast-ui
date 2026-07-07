# Dev origin storage startup recovery

## Status

- Persistent browser state can break the dev UI while a private/incognito window
  works.
- Clearing `localStorage` for the dev origin restored the UI in the observed
  case.
- Current stored values looked structurally valid: `codex-fast-ui.conversations.v2`,
  `codex-fast-ui.selected-effort`, and `codex-fast-ui.selected-model`.
- Do not fix this by asking users to clear all site data. That hides the bug.

## Goal

Make the app recover automatically from stale or incompatible own-origin state
without deleting unrelated browser data.

## Work items

- [ ] Reproduce with a saved broken origin-state snapshot before changing code.
- [ ] Identify whether the failing state is one of our `localStorage` keys,
  Dioxus bootstrap state, Cache API state, or another origin-scoped store.
- [ ] Add a small storage schema/version marker for fast-ui-owned browser state.
- [ ] On boot, validate only fast-ui-owned keys and remove/rewrite incompatible
  values before Dioxus state reads them.
- [ ] Preserve valid conversation cache entries when only one stored key is
  invalid.
- [ ] Add a regression test for invalid stored conversation/model/effort values.
- [ ] If the failure is generated asset/cache state rather than app data, add a
  one-shot self-healing reload path that clears only fast-ui-owned caches.
- [ ] Document the neutral recovery behavior without naming a specific browser.

## Constraints

- Do not clear all `localStorage`.
- Do not clear unrelated origin data.
- Do not mention a specific browser in code or docs.
- Do not run recovery on every load; it should be schema/error driven.
