# Real app-server + fake LLM E2E

Add a second browser E2E layer that runs the real `codex app-server` against an
isolated test state and a deterministic fake LLM provider.

## Why

The current `scripts/e2e/live-submit-refresh.sh` fake app-server is useful for a
fast, deterministic UI/protocol smoke test, but it can drift from real
app-server behavior. A real app-server + fake LLM test should prove the actual
`thread/start`, `thread/resume`, `turn/start`, live notification, reconnect, and
streaming delta path without touching the user's real Codex state.

## Shape

- Keep the existing fake app-server E2E as the cheap smoke test.
- Add a separate opt-in E2E script, not a pre-commit hook.
- Use an isolated `CODEX_HOME` or equivalent app-server state directory under
  `.agents/artifacts/`.
- Run a local fake LLM endpoint/provider that streams slow, deterministic chunks
  such as `LIVE_SUBMIT` followed by the final suffix.
- Assert partial text is visible before the final answer and that steady-state
  streaming does not rely on repeated `thread/read` polling.
- Use the result to decide whether partial-before-final failures are UI/render
  propagation issues or fake-server artifacts.

## Guardrails

- Do not run against the user's live Codex DB.
- Do not replace the fake app-server test; this is a stronger integration layer.
- Do not add it to pre-commit while parity work is still moving.
