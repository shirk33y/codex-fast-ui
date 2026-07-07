# Headless Dioxus menu/select primitives

## Context

Planck research confirmed that `DioxusLabs/dioxus-components` is still the best
headless/unstyled primitive source for menu/select/popover behavior, but the
published crate is not a stable target for this repo:

- `DioxusLabs/components` `main` still pins `dioxus = 0.7.8`.
- The published `dioxus-primitives` crate is `0.0.0`/`0.0.1` quality, not a
  durable dependency target.
- PR `DioxusLabs/components#278` bumps primitives to Dioxus 0.8 and should be
  tried first against this repo's `dioxus = 0.8.0-alpha.0`.
- Local spike result: PR `#278` at
  `ff5198207a3a822d344401cfcb704f180591d2e3` compiles in this repo and can be
  used from repo `rsx!`, including `DropdownMenuItem::on_select`; runtime
  validation later showed Cargo pulls a parallel Dioxus 0.7.x stack through the
  primitive crate. The dependency was removed and only the minimal
  outside-dismiss behavior was copied locally.
- Follow-up implementation result: primitive `DropdownMenuItem` was not a good
  fit for searchable model/project selects because its roving-focus
  ownership fights the search input focus. Those selects now keep local option
  buttons and copy only the primitive outside-dismiss pattern; effort uses the
  same local popup without search, and the sidebar thread menu now uses the
  same local outside-dismiss helper.
- `dioxus-nox` is not a full replacement: it targets 0.7.x, has select-like
  pieces, and lacks dropdown-menu/popover coverage.
- `floating-ui-core` may help positioning only; it is not a full headless UI
  layer.

## Tasks

- [x] Spike `dioxus-primitives` from `DioxusLabs/components#278` in a small
  branch or temporary dependency override.
- [x] Verify compatibility with `dioxus = 0.8.0-alpha.0` using one existing
  popup/select component path, preferably model/effort select.
- [x] If the PR branch compiles, replace ad hoc menu behavior where it fits:
  - [x] model select uses a local searchable overlay plus primitive-derived
    outside-dismiss behavior
  - [x] effort select uses a local plain overlay plus primitive-derived
    outside-dismiss behavior
  - [x] project select uses a local searchable overlay plus primitive-derived
    outside-dismiss behavior
  - [x] sidebar thread menu
  - [ ] future project action menus, if any are added
- [x] Copy/vendor only the minimal primitive pattern needed for
  dropdown/popover/select rather than adding a registry dependency. The full
  `dioxus-primitives` dependency was removed because it mixed Dioxus 0.7.x with
  the app's Dioxus 0.8 alpha runtime.
- [x] Keep all styling local with Tailwind classes; primitive code should own
  behavior only where it does not break searchable input focus. The current
  select overlay owns search focus locally and uses primitive-derived
  outside-click/focus-dismiss semantics.
- [x] Add Rust tests for state/adapters after the primitive choice is settled.
- [x] Add one browser smoke for menu/select open/select/close behavior on test
  ports, not 10000.
  `scripts/e2e/live-submit-refresh.sh` now covers model/project search focus
  and filtering, effort plain popup behavior, Escape/outside-click close, and
  pointer cursors via `agent-browser`. Playwright remains optional smoke/debug
  tooling, not the required repo E2E path.
- [x] Record source permalinks if any primitive code is copied or closely
  adapted.
  The outside-dismiss helper in `src/components/popup.rs` records the upstream
  permalink.

## Acceptance

- Model, effort, project, and sidebar menus share the same visual language;
  model/project searchable selects, effort plain select, and sidebar menu use a
  small local behavior layer.
- Menus are keyboard-usable and close on outside click/Escape.
- No dead visible menu rows are introduced.
- Full verification is run once near the end, not after every small edit.
