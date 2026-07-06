# Session Importer Rust Candidate Review

## Context

codex-fast-ui needs a practical path for importing histories from external
coding agents. The immediate question is whether to depend on llm-archive
exports, port ingestors to Rust, or reuse one of the existing Rust/CLI projects
that already parse multiple agent formats.

The current Codex external-agent import path is not a full-fidelity native
session bridge. It imports external sessions into Codex rollout-like records and
preserves source provenance/ledger behavior, but rich tool calls and tool
results are not guaranteed to map 1:1 to native Codex event items. Any fast-ui
implementation should keep a richer intermediate model before lowering to the
current Codex import contract.

## Candidate Ranking

| Rank | Candidate | Format coverage | Write/import support | Portability | Recommendation |
| --- | --- | --- | --- | --- | --- |
| 1 | cross_agent_session_resumer / casr | Broad: Codex, Claude Code, Cursor, OpenCode, Gemini, Aider, Amp, ChatGPT, Cline, Kiro, Factory, Pi-Agent, and related providers | Read and write via a provider trait | Rust library plus thin CLI, modest dependency shape | Best starting point for a fast-ui-native importer |
| 2 | coding_agent_session_search / cass | Broadest connector/test surface, around twenty connector modules plus many conformance tests | Primarily read/index/search | Rust, but large app dependency tree; many connectors live behind franken_agent_detection | Best parser heuristic and fixture source, not the core dependency |
| 3 | transession | Codex, Claude, and its own IR | Read and write | Small Rust crate with clean IR | Best minimal reference for a Codex/Claude adapter |
| 4 | claudex | Claude, Codex, Copilot, Pi, OpenClaw, PR-like providers | Index/query/export | Rust library, analytics-oriented | Useful for indexing/export ideas, not migration core |
| 5 | agent-chorus | Codex, Claude, Gemini, Cursor, Hermes paths | Read/compare/handoff | Rust CLI plus Node package/scripts | Useful UX/handoff reference, not ideal as a dependency |
| 6 | cli-continues | Many formats, including Codex, Claude, Cursor, Gemini, OpenCode, Amp, Kiro, Kimi, Qwen | Resume/handoff | TypeScript/Node | Good behavior reference; not a Rust port base |
| 7 | codex-claude-transfer | Codex and Claude | Bundle import/export | Go | Good bundle/manifest/ledger ideas, limited format scope |
| 8 | ctxmv | Claude Code, Codex, Cursor | Migrators | Swift/macOS package | Not a fit for fast-ui's Rust path |

## Decision

Use casr as the first Rust implementation reference. It has the right shape for
fast-ui: a public library, canonical session IR, provider discovery, per-provider
read/write implementations, and resume/import concepts that map to the UI
workflow.

Do not embed cass wholesale in fast-ui. Its parser coverage is the best of the
surveyed projects, but the crate is a full search/index application with a much
larger dependency graph. Treat cass as a source of parser edge cases, tests, and
connector behavior to compare against casr.

Keep llm-archive compatibility as a parallel path for providers whose ingestion
is expensive to port, especially web sources and Windsurf. llm-archive already
owns complex Python/browser/profile logic; fast-ui should not reimplement that
until the Rust path proves it needs full offline independence.

## Recommended fast-ui Shape

1. Add a server/native-only importer module behind a feature or target gate.
2. Convert provider-native files into a rich intermediate session model modeled
   after casr `CanonicalSession`.
3. Lower that intermediate model into the current Codex external-agent import
   contract only at the boundary.
4. Preserve original source path, content hash, title/preview, cwd/workspace,
   provider slug, message timestamps, and tool-call/tool-result metadata.
5. Render imported tool/reasoning blocks from preserved metadata where the Codex
   import path cannot express them natively.

## Spike Plan

1. Vendor or add a git dependency on casr in a throwaway branch and build only
   native/server targets.
2. Import small fixtures for Codex, Claude Code, Cursor, OpenCode, and Gemini.
3. Compare casr output against cass connector behavior for the same fixtures.
4. Prototype a `CanonicalSession` to Codex external-agent import adapter.
5. Add renderer tests for imported tool calls, tool results, reasoning, missing
   cwd, duplicate source hashes, and partial failures.
6. Revisit llm-archive once its web and Windsurf ingestor investigation has a
   fixture-backed export contract.

## Open Questions

- Should fast-ui store the richer canonical import record separately from the
  Codex-lowered session so future renderers can recover tool-call structure?
- Should the first UI expose provider-specific import choices, or only a generic
  "Import external session" flow backed by auto-detection?
- Should llm-archive export Codex external-agent JSON directly, or export a
  provider-neutral manifest that fast-ui lowers locally?
