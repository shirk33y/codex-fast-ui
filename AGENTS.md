# codex-fast-ui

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
