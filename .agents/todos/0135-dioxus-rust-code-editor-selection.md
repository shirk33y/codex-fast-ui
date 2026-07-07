# Dioxus Rust code editor selection

## Context

Research compared Rust-only editor/highlighter options for adding a code editor
surface to the Dioxus web UI.

## Recommendation

Use `dioxus-code-editor` as the first implementation candidate.

Reasons:

- It is Rust-only and targets Dioxus directly.
- It is a controlled editor component, not just a static renderer.
- Its API shape matches the expected app need: `value`, `language`, `theme`,
  `line_numbers`, `read_only`, and `oninput`.
- It builds on `dioxus-code`, so the lower-level renderer/highlighter remains a
  fallback if the full editor proves too heavy or unstable.

## Package notes

- `dioxus-code-editor`: best candidate for a Dioxus-controlled editor. It
  combines an editable input/textarea layer with `dioxus-code`.
- `dioxus-code`: good base/fallback for highlighting and read-only rendering.
  It supports compile-time `code!`, runtime `SourceCode`, feature-flagged
  languages, and multiple themes.
- `engrave`: Rust-only Dioxus text editor experiment using `ropey`,
  `tree-sitter-*`, `wasm-bindgen`, and `web-sys`, but its last crate release is
  `0.1.0` from 2023. Do not pick it for production without a fresh spike.
- `exlee/dioxus-editor`: avoid. The project describes itself as highly
  unstable, has one commit, no release, and no durability signal.
- `freya-code-editor` / Freya: viable for native GUI work only. Freya is
  Dioxus-powered Skia UI, not web Dioxus. Useful if the repo later grows a
  native-only editor surface.

## Tasks

- [ ] Spike `dioxus-code-editor` in the smallest relevant app surface.
- [ ] Verify compatibility with this repo's current Dioxus version and web
  target.
- [ ] Confirm dynamic `value` updates and `oninput` round-trip correctly through
  existing component state.
- [ ] Test at least one language mode that matches likely usage: Rust, JSON,
  Markdown, or shell.
- [ ] Check theme and line-number styling against the current UI palette.
- [ ] Verify read-only mode for transcript/rendered-code use cases.
- [ ] If the full editor is not viable, spike `dioxus-code` as a read-only
  renderer/highlighter and document what editing behavior would need local code.
- [ ] Do not add `engrave`, `exlee/dioxus-editor`, or Freya dependencies unless
  a separate native/editor architecture decision explicitly calls for them.
- [ ] Add focused regression tests for state adapters or editor props once the
  package choice is made.
- [ ] Run one browser smoke check if the editor becomes user-visible in the web
  UI.

## Acceptance

- The repo has one confirmed Rust-only path for editable Dioxus code text.
- Read-only code rendering has a documented fallback if the editor component is
  too unstable.
- Package choice avoids stale or native-only dependencies for the web UI.
- Any copied or closely adapted code records upstream GitHub permalinks with
  commit hashes and line ranges.
