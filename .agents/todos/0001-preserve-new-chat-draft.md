---
priority: high
effort: m
status: active
next_candidate: true
---

# Preserve new chat draft

## Problem

When the user types a prompt or attaches context in the new-chat composer and
then leaves the new-chat view, that input must not disappear.

## Expected behavior

- Keep the prompt text as a draft when navigating away from a new chat.
- Keep attachment/context selections with the same draft.
- Restore the draft when returning to the new-chat view.
- Clear the draft only after a successful submit or an explicit discard action.

## Notes

The draft should be modeled as UI state, not inferred from a thread transcript,
because a new chat may not have a thread id yet.
