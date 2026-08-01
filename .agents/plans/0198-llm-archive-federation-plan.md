# llm-archive Federation Plan

## Status

Proposed architecture and implementation sequence. This plan supersedes the
"import bridge first" direction in `.agents/todos/0119-llm-archive-import-compatibility.md`
as the product architecture, while retaining explicit import as one optional
workflow. It complements the importer research in
`.agents/plans/0121-session-importer-rust-candidate-review.md`.

## Goal

Make codex-fast-ui the fast, unified conversation UI for:

- live Codex threads, including start, steer, interrupt, approvals, and streamed
  updates;
- read-only history from every provider supported by llm-archive;
- explicit continuation of an archived conversation as a new Codex thread.

Preserve one owner for each kind of state and keep the integration replaceable
while llm-archive is rewritten in Rust.

## Decision

Use **read-only backend federation**, with **on-demand import into Codex** as a
separate explicit action.

- Codex app-server remains the sole authority for live Codex state and actions.
- llm-archive remains the sole authority for provider sync, normalized history,
  search, backups, embeddings, and archive database writes.
- codex-fast-ui combines summaries, search results, and rendered history from
  both sources on its server side.
- Archived conversations are read-only. `Continue in Codex` creates a new Codex
  thread and records provenance; it never turns the archived row into a fake
  live thread.
- The UI never reads either SQLite database directly and never starts an
  implicit sync while listing, searching, or reading history.

This is federation, not a data merger. It avoids making either private storage
schema a cross-project API.

## Why This Is Better

| Option | Main benefit | Main cost | Decision |
| --- | --- | --- | --- |
| Move llm-archive into codex-fast-ui | One process/package | UI inherits nine providers, browser auth, scheduler, jobs, backups, embeddings, migrations, and writer coordination | Reject |
| Bulk-import archive history into Codex | One visible thread store | Lossy projection, duplicate data, noisy Codex history, upstream import/schema drift | Reject |
| Read llm-archive SQLite from fast-ui | Shortest first prototype | Schema and extension coupling, duplicated queries, unsafe ownership, no version negotiation | Reject |
| Federate through a versioned archive API | Clear ownership, full provider fidelity, independent releases, Rust rewrite stays transparent | Requires a small adapter and merge policy | Adopt |
| Import one archived thread on demand | Simple continuation workflow | Snapshot only; not a search/browse architecture | Adopt as complement |

Full migration into either repository creates more coupling than it removes.
Federation keeps both projects small in purpose:

- llm-archive answers: "What conversations exist, and what did they contain?"
- Codex app-server answers: "What is this active Codex thread doing now?"
- codex-fast-ui answers: "How does the user browse, read, and act on both?"

## Current Integration Seams

codex-fast-ui already has the right server-side boundary:

- `list_threads` and `read_thread` hydrate Codex data through app-server;
- `stream_turn_events` owns live notification flow;
- `ConversationSummary`, `Turn`, and `ThreadItem` are the UI-facing model;
- browser code reaches host capabilities through Dioxus server functions.

llm-archive already has the right normalized source data:

- thread identity, source, title, and timestamps;
- ordered messages with roles;
- ordered typed parts with visibility/searchability metadata;
- structured tool name, input, result, and error state;
- read-only list, search, and get concepts in MCP and database code.

The missing seam is a bounded, versioned archive API. Current MCP list/get
operations are too loose for an interactive UI: lists need cursors, all queries
need explicit limits, and results need a stable schema/version.

## Ownership Boundaries

### Codex app-server owns

- native Codex thread list/read for active threads;
- thread start, resume, steer, interrupt, rename, and archive actions;
- approvals and live turn lifecycle;
- live event ordering and reconciliation.

### llm-archive owns

- provider discovery, authentication, sync, watches, jobs, and retries;
- the archive database and its single-writer policy;
- source-native normalization and provenance;
- FTS/vector search, exports, backups, and retention;
- archive revision/generation used for cache invalidation.

### codex-fast-ui owns

- server-side federation and source failure isolation;
- UI identity, source badges, filters, routes, and capabilities;
- projection from archive records into the existing rendering model;
- explicit continuation/import UX;
- short-lived read caches, never canonical history.

## Contract

Define a transport-neutral `Archive API v1` before changing the UI. The same
schema must back MCP and stable CLI JSON so it can be tested independently and
survive the Python-to-Rust replacement.

### Required operations

- `capabilities`: API version, schema version, providers, search modes, archive
  revision, and supported projections;
- `list_conversations`: cursor, limit, provider filters, updated range, and
  deterministic ordering;
- `search_conversations`: query, cursor, limit, provider filters, and explicit
  ranking metadata;
- `get_conversation`: namespaced identity plus optional message/page cursor;
- `export_conversation`: normalized continuation bundle, added only for the
  continuation phase;
- `health`: readable state and version mismatch details, without running sync.

All list/search operations must reject an absent or excessive limit. Reading a
large thread must be bounded or streamed in message pages. API calls must be
read-only and must not mutate provider state, update sync timestamps, or trigger
embedding work.

### Identity

Never pass a bare string as a globally unique conversation ID.

```text
ConversationRef
  backend: codex | archive
  source: codex | chatgpt | claude | ...
  source_thread_id: provider-native stable ID
  archive_thread_id: optional normalized archive ID
  codex_thread_id: optional native Codex ID
```

URLs and server calls use a namespaced encoded key. Provenance links connect an
imported Codex thread to its archived source without replacing either identity.

### UI capabilities

Each summary carries capabilities instead of making the renderer infer behavior
from provider names:

```text
can_read
can_stream
can_submit
can_steer
can_interrupt
can_continue_in_codex
```

Only app-server-backed Codex rows can expose live actions. Archive rows expose
read/search and, after the continuation phase, `can_continue_in_codex`.

## Transport Choice

Keep the contract independent of transport.

### First production transport

Use one persistent, local MCP/stdio child owned by the codex-fast-ui server:

- no new listening port or authentication surface;
- reuses llm-archive's existing read-only MCP boundary;
- keeps SQLite paths and schema out of fast-ui;
- can switch from Python to Rust behind the same protocol;
- also improves the same MCP surface used by agents.

Add matching stable CLI JSON commands for diagnostics, fixtures, and shell use,
but do not build the interactive UI around spawning one CLI process per page or
search request.

### Deferred transports

- Add a Unix-socket service only if profiling shows the persistent stdio child
  is a bottleneck or multiple local clients need one shared reader.
- Add authenticated HTTP only for a real standalone remote API requirement.
  Browser/mobile clients should initially call the Dioxus server, which proxies
  archive reads locally.
- Do not link an llm-archive Rust crate directly at first. It would couple
  release cadence and dependency graphs. Reconsider only after a stable Rust
  core exists and both projects benefit measurably.

## UI Data Model Changes

Extend, rather than replace, the existing view model:

- add `ConversationRef`, `ConversationOrigin`, and `ConversationCapabilities` to
  conversation summaries;
- add provider label/icon and optional provenance link;
- keep `Turn` and `ThreadItem` as the only renderer input;
- keep the live reducer Codex-only;
- place archive parsing/projection in a pure server-side adapter.

Do not add provider-specific branches to components or the live event reducer.
Unsupported archive structure becomes a lossless generic/raw item with metadata,
not a misleading Codex-specific item.

### Archive projection

- user text -> turn user message;
- assistant text -> agent message;
- reasoning part -> reasoning item;
- structured tool part -> dynamic tool call by default;
- command or MCP item -> specialized item only when normalized metadata proves
  that semantic kind;
- tool result/error -> paired tool output and error state;
- system/tool-only messages, attachments, and unknown parts -> explicit generic
  item, preserving timestamps and raw metadata needed for a later richer view.

The adapter should be one deterministic function from an archive conversation
to `Vec<Turn>`, covered by provider fixtures. Provider parsers remain entirely in
llm-archive.

## List, Search, and Deduplication

### Initial presentation

- one sidebar with source/provider filters and visible badges;
- live/recent Codex rows first;
- archive rows fetched lazily with bounded cursors;
- archived view shows a read-only banner and replaces the composer with
  `Continue in Codex` once that feature exists.

### Search

Run Codex and archive searches independently, in parallel, then group results by
backend initially. Do not interleave incomparable app-server and FTS/vector
scores as if they shared one ranking scale. Preserve per-backend cursors.

### Duplicate Codex rows

An active Codex thread may also exist as an archived snapshot. Prefer the native
app-server row and attach archive provenance/status to it. Never show an archive
snapshot as live. When identity cannot be proven, show both with clear badges
rather than deduplicating by title or approximate timestamp.

## Failure Model

- Archive unavailability must not hide, delay, or disable Codex threads.
- Codex app-server unavailability may still allow archive browse/search.
- Version mismatch must produce one actionable backend-scoped error.
- Timeouts and cancellation are per backend.
- Partial archive projection preserves readable text and reports unsupported
  parts; it does not fail the whole thread.
- The UI never retries sync jobs and never uses force flags. A future manual
  sync action must be explicit, source-scoped, and separate from read/search.

## Continuation in Codex

Implement only after archive browsing is stable.

1. User opens an archived thread and selects `Continue in Codex`.
2. UI requests a versioned normalized continuation bundle from llm-archive.
3. UI previews provider, title, date range, cwd/workspace availability, and any
   fidelity warnings.
4. Server lowers the bundle at one boundary into the supported Codex external
   import contract.
5. Codex creates a new native thread; no existing thread is overwritten.
6. The existing Codex external-agent importer owns idempotency and stores source
   identity plus content hash in its import ledger. llm-archive computes and
   supplies the stable source reference/hash; fast-ui does not maintain a second
   ledger and llm-archive does not record consumer-specific import state.
7. UI navigates to the new live thread and preserves a link back to the archive.

For the same source reference and content hash, the Codex importer returns the
already imported thread and fast-ui navigates to it. For the same source with a
new hash, the preview reports a newer archive revision and requires confirmation;
because no safe merge exists, Codex creates a new revision thread linked to the
same archive provenance. The archive row is never changed.

Use the previous casr/cass research for import fixtures and edge cases. Treat
Codex external-agent import as a lossy lowering target, not as the archive's
canonical schema. Never bulk-import all history merely to make it visible.

## Delivery Phases

### Phase 0: align docs and freeze boundaries

- Update `docs/architecture.md` and `docs/roadmap.md`: they still describe
  bounded `thread/read` polling as current architecture, while the live code and
  README use streamed app-server notifications.
- Mark todo 0119's import-first direction as superseded by this federation plan.
- Record the ownership table and the no-direct-SQLite rule in architecture docs.
- Define Archive API v1 fixtures and compatibility policy in llm-archive.

Exit: both repositories agree on ownership, API versioning, and source identity.

### Phase 1: make llm-archive a bounded read API

- Add versioned response envelopes and capabilities.
- Add explicit limit/cursor/provider filters to list/search.
- Add bounded/paged conversation reads.
- Expose typed message parts and tool metadata without provider raw-schema leaks.
- Implement matching MCP and CLI JSON contract tests against temporary DBs.

Exit: fixture clients can list, search, page, and read without touching a live DB
or starting sync.

### Phase 2: add backend federation to fast-ui

- Introduce namespaced references, origins, and capabilities.
- Wrap current app-server list/read behavior in a Codex backend without changing
  live semantics.
- Add an archive backend using one managed MCP child.
- Isolate backend timeouts/errors and cancel obsolete requests during switching.

Exit: disabling or killing llm-archive does not regress native Codex behavior.

### Phase 3: project and render archive history

- Implement one pure archive-to-turn adapter.
- Add golden fixtures for Codex, Claude Code, ChatGPT, Claude, OpenCode, and one
  tool-heavy thread; add provider coverage as normalized structures differ.
- Preserve unsupported parts and provenance.
- Page long histories without rebuilding the entire DOM/state tree.

Exit: archive threads render through existing components with documented fidelity.

### Phase 4: complete browse/search UX

- Add source filters, badges, archive read-only state, backend-scoped errors, and
  stable namespaced routes.
- Add parallel grouped search and independent pagination.
- Deduplicate proven Codex identities, preferring the app-server row.
- Cache bounded archive pages by archive revision on the server only.

Exit: thousands of archived threads remain responsive and never block live Codex.

### Phase 5: add explicit continuation

- Add normalized export bundle and preview.
- Add one lowering adapter to Codex external import.
- Pass stable provenance/hash into the existing Codex import ledger and add
  partial-fidelity warnings; do not add a fast-ui ledger.
- Navigate to the newly created native thread.

Exit: continuation is repeat-safe, explicit, and never mutates the archived source.

### Phase 6: swap in Rust llm-archive

- Run the same Archive API contract fixtures against Python and Rust builds.
- Switch the configured executable only after parity passes.
- Remove Python-specific launch assumptions from fast-ui.
- Consider Unix socket or a shared Rust crate only after latency and packaging
  measurements justify more coupling.

Exit: fast-ui needs no schema, renderer, or routing change for the Rust cutover.

## Phase Verification Commands

These are the minimum planned checks once each named test target exists. Archive
contract tests must construct their database through pytest `tmp_path` fixtures
and assert that it differs from the configured live database before opening it.
No command below enables browser E2E, installed-Codex contract checks, sync, or
force behavior.

| Phase | Command | Expected result |
| --- | --- | --- |
| 0 | `git diff --check -- docs .agents` in each changed repository | No whitespace errors; ownership and API decisions appear in both repositories |
| 1 | `uv run pytest -q tests/test_archive_api_contract.py` in llm-archive | Capabilities, enforced limits, cursors, paging, read-only behavior, and version errors pass on temporary DBs |
| 1 | `uv run pytest -q tests/test_cli.py -k 'json or mcp or conversation'` in llm-archive | Existing CLI/MCP behavior remains compatible or has an intentional versioned failure |
| 2 | `cargo test --quiet archive_backend` in fast-ui | Managed MCP lifecycle, timeout, cancellation, version negotiation, and archive failure isolation pass |
| 2 | `cargo test --quiet federated_conversation` in fast-ui | Namespaced identities, capabilities, merge policy, and Codex-only fallback pass |
| 3 | `cargo test --quiet archive_projection` in fast-ui | Provider fixtures produce deterministic turns and preserve unsupported parts |
| 4 | `cargo test --quiet archive_browse` in fast-ui | Filters, grouped search, paging, routes, deduplication, and backend-scoped errors pass |
| 4 | `scripts/check.sh` in fast-ui with optional live/E2E flags unset | Format, lint, unit/integration tests, and static checks pass; live Codex and browser checks report skipped |
| 5 | `cargo test --quiet archive_continuation` in fast-ui | Same hash reuses the existing import, changed hash requires confirmation/new revision, provenance survives |
| 6 | `uv run pytest -q tests/test_archive_api_contract.py --backend=python --backend=rust` in llm-archive | Both implementations pass the identical serialized request/response fixtures |

If the final pytest runner cannot support repeated `--backend` flags cleanly,
replace the last command with one small contract-runner script; do not duplicate
the fixture assertions across Python and Rust test suites.

## Test Strategy

All llm-archive tests use temporary databases and fixture exports. No test,
benchmark, screenshot workflow, or contract check may target the configured live
archive database.

Minimum coverage:

- API version negotiation, missing/excessive limits, cursors, and cancellation;
- two-backend merge with one backend unavailable or slow;
- stale archived Codex snapshot versus live app-server thread;
- source identity collision and unknown identity behavior;
- user/assistant/reasoning/tool call/tool result/error projection;
- unknown part preservation;
- long-thread paging and sidebar pagination;
- duplicate continuation request and changed content hash;
- Rust/Python contract fixture parity;
- no sync/job/provider-state change after list/search/read calls.

Use unit and server integration tests first. Browser E2E is reserved for the
small final UX surface after explicit approval under the repository rules.

## Acceptance Criteria

- Existing Codex live streaming and actions behave identically with archive
  integration enabled, disabled, or unavailable.
- Archive list/search/read is bounded, read-only, and responsive for the current
  multi-thousand-thread corpus.
- fast-ui contains no llm-archive SQLite queries, provider parsers, sync code, or
  backup logic.
- llm-archive contains no Dioxus/Codex UI state.
- Archive rows never expose submit, steer, interrupt, or approval actions.
- Search results identify their backend/provider and do not compare unrelated
  rank scales.
- Proven Codex duplicates prefer the native live row; uncertain matches remain
  separate.
- `Continue in Codex` creates a new linked thread with explicit fidelity warnings
  and idempotency protection.
- Python and Rust llm-archive implementations pass the same API fixtures.
- No verification step touches the live archive DB or runs a force sync.

## Non-goals

- replacing Codex app-server;
- making llm-archive a second live Codex controller;
- bidirectional message synchronization;
- editing archived provider conversations;
- exposing archive SQLite over the network;
- bulk-migrating all archive data into Codex;
- reimplementing provider ingestion in fast-ui.

## First Implementation Slice

Keep the first PR intentionally narrow:

1. Archive API v1 schema/fixtures in llm-archive for capabilities, bounded list,
   and one bounded get operation.
2. `ConversationRef`, origin, and capabilities in fast-ui.
3. A fixture-backed archive adapter that renders one read-only conversation.
4. No search merge, no continuation, no sync control, and no HTTP service yet.

This slice validates the durable boundary before either project absorbs more
integration code.
