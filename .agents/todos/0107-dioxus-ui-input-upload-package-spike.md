# Dioxus UI/input/upload package spike

## Context

Subagent research identified a small set of Dioxus-compatible crates worth
prototyping for conversation UI polish, composer input behavior, attachments,
image preview, and upload ergonomics.

## Recommended candidates

- `DioxusLabs/dioxus-components` / `dioxus-primitives`: evaluate `VirtualList`,
  `ScrollArea`, `Dialog`, `Tooltip`, `DropdownMenu`, `Popover`, `Select`,
  `Toolbar`, and `Collapsible`. Treat as source/vendor candidate until release
  stability is clear.
- `gloo-file`: browser-side blobs, drag/drop reads, image previews, and upload
  payload preparation.
- `rfd`: async file picker fallback for web/native picker ergonomics.
- `gloo-events`: keyboard shortcuts, outside-click handling, drag/drop events,
  and composer event listeners.
- `gloo-timers`: debounced draft persistence, autoscroll throttling, and idle
  refresh loops.
- `arboard`: keep as native clipboard/paste-to-upload adapter; use browser APIs
  for web clipboard.
- `dioxus-client-storage`: evaluate only behind a small spike for draft text,
  attachment metadata, dismissed notices, and per-thread UI state.

## Avoid for now

- `dioxus-clipboard`: targets older Dioxus native renderer versions.
- `dioxus-icons`: currently trails our Dioxus `0.8.0-alpha.0` line.
- `dioxus-nox`: docs warn it is not battle-tested.
- `dioxus-std`: unstable API surface; avoid as a foundational dependency.

## Acceptance

- Prototype one component path with official primitives: model select, effort
  select, tooltip, dialog, or scroll area.
- Prototype one attachment path with web preview: picker, drag/drop, paste image,
  thumbnail rendering, remove attachment.
- Add focused Rust tests for state/adapters where possible.
- Add one headless browser/E2E check for picker/preview behavior if browser APIs
  are involved.
