# codex-fast-ui

## Rendering parity

- `extracted/` holds the Codex Desktop app bundle (asar-unpacked webview assets).
  It is the ground truth for rendering. Index it as
  `var-home-shirk3y-work-codex-fast-ui-extracted` via CMM.
- Always compare against desktop before deciding how a block renders: hidden vs
  visible, collapsible vs inline, indent level, display name, icon, status.
  Don't guess from the codex CLI/tui or from memory.
- Use `.agents/scripts/` tooling (analyze-render-rules, normalize-dom,
  compare-conversation-rendering) to diff our render against the desktop dump.

## Tests

- Test files live alongside the module they test, in the same directory.
- Naming convention: `<module>_test.rs` (e.g. `lifecycle_test.rs` for `lifecycle.rs`).
- Each test file is declared as a module in the parent file:
  ```rust
  #[cfg(test)]
  mod lifecycle_test;
  ```
- Use `#[cfg(test)]` gating on the module declaration, not inside the test file itself.
- Integration tests go in `tests/` at the crate root.

## File size

- Keep `.rs` files reasonably small: under 500 lines is the target.
- 1000 lines is the hard limit. Split into modules before hitting it.
