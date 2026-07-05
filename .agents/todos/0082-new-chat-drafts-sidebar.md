# New chat draft rows in sidebar

## Goal

When the user types at least one character in a New chat composer, create a
temporary sidebar row immediately. The row can be titled `New chat` until the
real app-server thread summary arrives.

## Required behavior

- Unsaved New chat prompt text is preserved when switching to another thread and
  back.
- Multiple unsent New chat drafts can exist at the same time, each with its own
  prompt text.
- Submitting a draft starts a real app-server thread, replaces the draft row with
  the persisted thread id, and keeps the live response visible.
- Add stable `data-testid` coverage for draft rows and composer state used by
  tests.
- Cover with unit tests for draft state helpers and headless web E2E.

## Constraints

- Web only for now.
- Do not use port `10000` in tests.
- Keep real app-server E2E coverage; fake-only tests are not enough.
