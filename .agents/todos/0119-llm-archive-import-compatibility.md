# llm-archive Import Compatibility

## Question

Decide how codex-fast-ui should support additional external-agent history
formats that are already ingestible by llm-archive.

## Focus

- Compare the current Codex external-agent import protocol with a potential
  llm-archive Codex-compatible export.
- Identify UI/protocol changes needed for importing a directory or manifest of
  normalized sessions instead of only Claude Code-style session files.
- Preserve existing Codex import expectations: preview/title, cwd validation,
  import progress, partial failures, dedup/ledger behavior, and readable error
  reporting.
- Verify how imported tool calls/results should render in conversation parity
  views.
- Coordinate with the llm-archive investigation of web and Windsurf ingestors
  before deciding whether to depend on llm-archive output or port parsers to
  Rust.

## Likely Direction

Prefer a Codex-compatible export bridge in llm-archive first. It keeps complex
provider logic out of the UI/protocol path and lets codex-fast-ui focus on
selection, progress, validation, and rendering. Revisit a Rust port only if the
dependency or packaging cost is worse than reimplementing web auth and Windsurf
decoding.

After reviewing the cloned Rust/CLI candidates, the best fast-ui-native starting
point is `cross_agent_session_resumer` / `casr`: it has a public Rust library,
canonical IR, provider discovery, and per-provider read/write implementations.
Use `coding_agent_session_search` / `cass` as the broad parser/test reference,
not as the primary dependency, because it is a large search/index application.
See `.agents/plans/0121-session-importer-rust-candidate-review.md`.

## Deliverable

Create a plan covering:

- app-server protocol changes, if any,
- UI affordances for source/manifest selection,
- import progress and failure states,
- renderer expectations for imported tool/reasoning blocks,
- tests against small fixture exports from llm-archive.
