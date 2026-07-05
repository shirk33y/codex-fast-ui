---
priority: high
effort: l
status: active
next_candidate: true
---

# Rust smoke tests

Replace the current JavaScript smoke checks with Rust-owned verification.

Scope:

- app-server health and JSON-RPC handshake smoke without Node.js
- web runtime smoke that captures console errors, panics, failed requests, and empty render
- layout smoke that verifies stylesheet load, shell geometry, transcript blocks, and web/reference parity
- check/pre-commit path that runs without `npm` or `package.json`

Notes:

- Browser automation may still require an external browser binary, but the repo should not depend on Node.js or npm for smoke tests.
- Prefer Rust integration tests or small Rust binaries over shelling out to JavaScript.
