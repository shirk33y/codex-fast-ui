# Model List Defaulting Regression Tests

## Source
- `/var/home/shirk3y/stuff/opencodex/src/codex-catalog.ts`
- fast-ui model paths: `src/app_server.rs`, `src/main.rs`, `src/components/composer.rs`

## Goal
Lock down the model selector behavior before and during the model catalog port.

## Scope
- Test default model choice with app-server default, configured fallback, and unknown model.
- Test supported reasoning effort ordering and non-empty fallback to `medium`.
- Test display label vs wire model id preservation.
- Test that a provider/catalog failure does not clear the current selected model.

## Acceptance
- Rust tests fail on empty effort selection.
- Rust tests fail if model display name is submitted instead of wire id.
- Rust tests fail if catalog failure collapses the list to an unusable empty selector.
