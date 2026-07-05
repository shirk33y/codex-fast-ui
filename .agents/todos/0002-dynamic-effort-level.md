---
priority: normal
effort: m
status: active
next_candidate: false
---

# Dynamic effort level

## Problem

The composer currently exposes a static reasoning effort selector.

## Expected behavior

- Choose a sensible effort level from prompt complexity, task risk, and active
  model capabilities.
- Keep manual override available.
- Persist the user's override separately from the automatic recommendation.
- Show the effective effort clearly before submit.

## Notes

Model metadata already includes supported reasoning efforts, so the automatic
choice should stay within the selected model's advertised options.
