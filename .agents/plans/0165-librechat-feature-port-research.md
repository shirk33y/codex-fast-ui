# LibreChat Feature Port Research

Snapshot: 2026-07-08. Local LibreChat checkout was indexed with CMM at commit
`96367828e` (`fix: Align Agent File Attachment Ownership`). Public LibreChat
docs and the `v0.8.7-rc1` changelog were refreshed the same day.

## Decision Frame

LibreChat is a mature multi-user AI chat product. `codex-fast-ui` is a local
Dioxus client over the Codex app-server. Port concepts, not architecture:

- Keep Codex app-server as the protocol source of truth.
- Prefer local-first UI state, IndexedDB/cache reconciliation, and Rust tests.
- Avoid importing SaaS concerns: auth, tenants, billing, admin ACLs, Mongo-ish
  persistence, and generic provider aggregation.
- Treat LibreChat React patterns as behavior evidence, not implementation shape.

## Sources Reviewed

LibreChat docs:

- <https://www.librechat.ai/docs/features/agents>
- <https://www.librechat.ai/docs/features/artifacts>
- <https://www.librechat.ai/docs/features/skills>
- <https://www.librechat.ai/docs/features/subagents>
- <https://www.librechat.ai/docs/features/mcp>
- <https://www.librechat.ai/docs/features/resumable_streams>
- <https://www.librechat.ai/docs/configuration/librechat_yaml/object_structure/model_specs>
- <https://www.librechat.ai/changelog/v0.8.7-rc1>

Local LibreChat anchors:

- `client/src/utils/endpoints.ts:273` - model spec lookup, ephemeral agent
  defaults, soft default handling, icon/greeting/spec display reset.
- `client/src/hooks/SSE/useResumableSSE.ts:443` - active generation jobs,
  resumable stream subscription, resume-aware event handling, usage taps.
- `client/src/hooks/SSE/useResumeOnLoad.ts:89` - rebuilds a submission from
  active stream state after page load.
- `client/src/hooks/Artifacts/useArtifactProps.ts:17` - maps generated artifact
  type/language/content into renderable files/templates.
- `client/src/components/Chat/Messages/MessageNav.tsx:1` - message navigation,
  preview extraction, focus targets, drag/scrub behavior.
- `packages/api/src/agents/attachments.ts:22` - agent-scoped attachment context
  assembly.
- `packages/api/src/agents/memory.ts:400` - inline memory tool registration.
- `packages/api/src/agents/usage.ts` and
  `client/src/hooks/Chat/useTokenUsage.ts` - token/context usage plumbing.

Current `codex-fast-ui` anchors:

- `docs/architecture.md` - app-server source of truth, replaceable refresh loop,
  future push stream owner, IndexedDB hydrate/reconcile model.
- `docs/research.md` - Dioxus/reference architecture and component/library
  choices.
- `.agents/todos/0084-multi-agent-spawn-agent.md` - existing spawn-agent parity
  scope.
- `.agents/todos/0101-model-catalog-provider-metadata-port.md` - existing model
  catalog/provider metadata port.
- `.agents/todos/0102-usage-log-persistence-and-summary-port.md` - existing usage
  persistence/summary port.
- `.agents/todos/0107-dioxus-ui-input-upload-package-spike.md` - existing upload
  and attachment UI spike.
- `src/main.rs:3549` - live `thread/tokenUsage/updated` reducer already stores
  token usage raw items.
- `src/components/composer.rs:928` - model-specific effort options already exist.

## Tier 1 Port Candidates

### 1. Workspace Profiles From LibreChat Model Specs

LibreChat's `modelSpecs` are the strongest portable idea. They combine model,
provider, display name, icon, description, starters, soft default, prompt prefix,
capabilities, scoped skills, and scoped subagents into one user-facing profile.

Map this to `codex-fast-ui` as "workspace profiles" or "agent profiles":

- selected model and reasoning effort
- workspace/cwd or project label
- allowed Codex skills/subagents/tools where the app-server exposes them
- conversation starters for empty-thread composer state
- optional icon/color in the model selector and header
- soft default that guides first use but yields after explicit user choice

Why it fits: existing work already wants richer model metadata
(`0101`) and the composer already resolves model-specific efforts. A profile
layer can sit above model selection without pretending `codex-fast-ui` is a
general SaaS provider router.

First slice:

- Define a small Rust `ProfileSpec` model backed by local config or checked-in
  JSON/TOML.
- Show profiles in the existing model selector as grouped entries.
- Add empty-thread conversation starters derived from the selected profile.
- Persist "last explicit profile/model selection" separately from soft default.

Tests:

- soft default yields after explicit selection
- unknown app-server model remains selectable
- profile submits the correct wire model and effort

### 2. Resumable Stream/Job Recovery

LibreChat's resumable streams solve exactly the class of failure that matters
for a long-running Codex turn: refresh, reconnect, tab switch, and background
generation should not lose visible output.

Do not copy LibreChat's SSE/Redis design. Port the behavior:

- One app-server stream owner records deltas by stream/thread/turn/item id.
- UI subscribes to the stream owner and paints deltas live.
- IndexedDB stores enough event/item state to repaint instantly after reload.
- Reconnect runs `thread/read` and reconciles authoritative history.
- Active-turn state survives navigation until explicit stop/interrupt.

Why it fits: `docs/architecture.md` already calls the current refresh loop
replaceable and names push notifications plus `thread/read` reconciliation as
the direction. LibreChat provides a mature checklist for resume semantics:
active jobs, delta replay, sync-on-reconnect, dedupe, and explicit abort.

First slice:

- Introduce a client-side active-turn registry keyed by thread/turn.
- Persist streamed item fragments and terminal state in IndexedDB.
- On reload, hydrate from cache, then reconcile with `thread/read`.

Tests:

- switching away and back preserves an active stream
- reconnect does not duplicate deltas
- terminal error closes the active stream without pretending recovery succeeded

### 3. Context And Usage Gauge

LibreChat's latest changelog highlights real-time context/cost updates with
branch/total breakdowns. `codex-fast-ui` already receives token usage updates,
but the data is still mostly a raw timeline item.

Port as a compact local gauge:

- current turn input/output/total tokens when known
- thread/session totals
- model/context-window ratio when catalog metadata is available
- "unknown" state when app-server omits usage instead of treating missing as
  zero
- optional cost only when provider pricing is available and explicitly enabled

Why it fits: `0102` already scopes usage persistence and summaries. This plan
adds the interactive UI shape: visible, low-noise, and tied to model metadata.

First slice:

- Convert `thread/tokenUsage/updated` raw items into typed local state.
- Add a small header/composer gauge and a details popover.
- Back the popover with the future `0102` normalized usage records.

Tests:

- partial token events render as unknown/partial, not zero
- branch/thread totals update after stream events
- gauge stays hidden or neutral when no usage exists

### 4. Artifact Side Panel

LibreChat artifacts are useful because generated React/HTML/Mermaid/code/doc
outputs are treated as inspectable artifacts rather than chat text. For Codex,
the killer version is not "AI website builder"; it is a side panel for outputs
that deserve a stable surface.

Port target:

- code block/artifact promotion into a right-side panel
- Mermaid preview
- HTML preview in a sandboxed iframe where safe
- diff/patch preview with copy/apply affordances
- file/document preview where app-server or local tooling provides content

Why it fits: Codex produces code, diffs, command output, markdown plans, and
generated artifacts. A stable artifact panel reinforces desktop-like workflow
without turning the chat into a terminal transcript.

First slice:

- Detect Mermaid and large code blocks in assistant items.
- Add a side panel with preview/source tabs.
- Store selected artifact id in UI state per thread.

Tests:

- artifact selection survives thread refresh
- preview/source tabs do not mutate message rendering
- unsafe HTML remains sandboxed or source-only

### 5. Conversation Navigation Polish

LibreChat's MessageNav drag-to-scrub, hover timestamps, immediate titles, and
stable branch viewing are small but high-leverage features for long threads.

Port target:

- message minimap or rib navigation for long threads
- keyboard/focus navigation between user turns and assistant results
- hover timestamps and metadata without cluttering the main timeline
- branch/fork controls that keep the currently viewed branch stable when sibling
  branches change
- immediate local title placeholder, then app-server title reconciliation

Why it fits: `codex-fast-ui` is intentionally a richer UI than a terminal. This
is a low-protocol-risk way to improve real long-thread navigation.

First slice:

- Build a user-turn navigation rail from existing rendered item ids.
- Add focus/scroll-to-message behavior and compact previews.
- Add hover metadata for timestamps/provider/model when present.

Tests:

- navigation rail builds stable entries from thread items
- scroll/focus targets survive refresh
- branch selection does not jump after sibling updates

## Tier 2 Port Candidates

### Skills Catalog And Invocation UI

LibreChat skills are reusable `SKILL.md` bundles with manual/model/always
invocation, deployment skills, GitHub sync, active toggles, and agent scoping.
Codex already has skills at the environment level, so the port should expose and
scope existing capability rather than inventing a second skill runtime.

Useful pieces:

- `$` skill picker in composer
- profile-scoped allowed skills
- "always apply" profile affordance if app-server supports it
- read-only deployment/local skill display
- GitHub sync only if Codex gains a stable import/sync boundary

Avoid:

- duplicating Codex skill resolution
- UI-managed skill mutation unless there is a real Codex API for it

### MCP Server And Tool Selection UI

LibreChat's MCP surface is mature: chat dropdown, agent-builder integration,
OAuth status, user credential variables, UI-created servers, and per-tool
selection under a server.

Useful pieces:

- display configured MCP servers and connection/auth status
- group tools under server labels instead of flooding menus
- profile-scoped tool/server allowlists
- clear OAuth/credential status where app-server exposes it

Risk: Codex/Desktop already owns MCP config and tool discovery. `codex-fast-ui`
should stay a viewer/controller until the app-server exposes a safe settings
API.

### Agent-Scoped File Context

LibreChat separates temporary chat uploads from agent-level file context that is
folded into instructions. `codex-fast-ui` already has attachment UI and a
submit payload path, but not a complete context pipeline.

Useful pieces:

- attachment previews and token estimates
- explicit "attach to this turn" vs "pin to profile/workspace context"
- extraction status and failure visibility
- clear ownership of file context per profile/workspace

Risk: file extraction should not touch live user DBs or hidden Codex state. Keep
it local and explicit until app-server has a file/context contract.

### Projects / Workspaces

LibreChat private chat projects group conversations and scoped context. For
Codex, the equivalent is likely workspace/cwd grouping:

- project selector tied to repo path or app-server cwd
- per-project thread list filters
- per-project profiles/starters
- pinned docs/context only after file context is reliable

## Tier 3 / Avoid

- Multi-user auth, ACLs, roles, admin dashboards, and tenant controls.
- Billing, user balances, SaaS cost enforcement.
- Full generic provider/endpoints architecture.
- LibreChat database/backend structure.
- Code interpreter sandbox as a product feature unless Codex protocol creates a
  concrete need. Codex already executes through its own tooling model.
- LibreChat's React Query/Recoil/SSE stack. Dioxus/Rust state and app-server
  semantics should drive implementation.

## Suggested Sequence

1. Profile/model selector polish:
   - build `ProfileSpec`
   - add soft default and conversation starters
   - reuse `0101` provider/model metadata work
2. Resumable stream cache:
   - active-turn registry
   - IndexedDB fragment hydration
   - `thread/read` reconcile
3. Usage/context gauge:
   - typed reducer for token usage events
   - compact gauge plus details popover
   - align with `0102`
4. Navigation rail:
   - message/user-turn index
   - focus/scroll behavior
   - timestamps and branch stability
5. Artifact side panel:
   - Mermaid/code first
   - diff/HTML/doc previews later
6. Deeper integrations:
   - skill picker/profile scoping
   - MCP status/tool grouping
   - attachment-to-context pipeline
   - project/workspace grouping

## Open Questions

- Does the current app-server expose enough model/provider metadata to support
  profile-scoped context-window gauges without static hints?
- Which stream events are stable enough to persist as a replay log versus only
  a cache of reduced item state?
- Can Codex skill/subagent/MCP availability be queried through app-server, or
  must `codex-fast-ui` treat those as environment-provided read-only surfaces?
- Should profiles live in repo config, user config, or both?

## Immediate Follow-Up Todos

Create focused todos only after choosing a slice:

- `profiles-model-specs-port`: model spec/profile data model and selector UI.
- `resumable-stream-cache`: active-turn registry plus IndexedDB hydration.
- `usage-context-gauge`: typed token usage state and compact gauge.
- `message-navigation-rail`: long-thread minimap and focus navigation.
- `artifact-side-panel`: Mermaid/code preview panel.

