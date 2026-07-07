# Thread cache invalidation and skeleton loading

## Goal

Make conversation navigation feel nearly instant without showing stale or wrong thread state. Scope covers sidebar thread list, selected thread body, model/project metadata, cache invalidation signals, and skeleton loading for Dioxus UI.

User requested `.agets/todos`; this file uses the project-standard `.agents/todos/`.

## Current repo findings

- Browser persistence is currently limited to `localStorage`.
- `codex-fast-ui.conversations` stores a raw `Vec<ConversationSummary>` with `id`, `title`, `preview`, `cwd`, `updated_at`, and `status`.
- `codex-fast-ui.selected-model` and `codex-fast-ui.selected-effort` store simple user preferences.
- There is no current repo use of IndexedDB, CacheStorage, SessionStorage, service-worker cache, or thread-body browser cache.
- The app loads cached sidebar conversations once when the in-memory signal is empty, then replaces them after successful `thread/list`.
- The sidebar prefers the cached overlay if live frames have already made it newer than a server list. This is intentional and tested by `sidebar_conversations_prefer_live_cached_overlay`.
- Live frames already update and persist the sidebar cache through `apply_live_thread_list_frames_to_signal`.
- Selected thread content is not cached client-side. `read_thread` always calls `thread/read` with `includeTurns: true`; live output is held only in `LiveThreadSnapshot`.
- Search currently uses local filtering over cached conversations as a fallback and server `thread/search`/`thread/list` for fresh results.
- When switching to a known thread that has no `LiveThreadSnapshot`, the UI can only wait for `thread/read`; do not show text like `Thread is loading` for this transient state. Use a small thread skeleton/spinner now, and consider a full selected-thread cache only after measuring `thread/read` latency.

Key repo files:

- `src/main.rs`: resource setup, `load_thread_cache`, `save_thread_cache`, selected-thread read path, live-frame cache writes.
- `src/thread_notifications.rs`: sidebar overlay rules for `thread/started`, `thread/status/changed`, `thread/name/updated`, archive/delete/unarchive/close.
- `src/app_server.rs`: `thread/list`, `thread/read`, `thread/search`.
- `src/types.rs`: `ConversationSummary`.
- `src/components/shell.rs`: current loading/empty states.

## Codex storage findings

- Local Codex state DB has no thread content hash, ETag, revision, or checksum column for threads.
- `threads` has useful invalidation fields: `updated_at`, `updated_at_ms`, `recency_at`, `recency_at_ms`, `preview`, `title`, `status`-like archive/provider metadata, `rollout_path`, `model_provider`, `cwd`, git fields, and source fields.
- `_sqlx_migrations.checksum` is only migration metadata, not a thread cache key.
- `git_sha`/commit hash fields describe the repo state attached to the thread, not the thread transcript.
- Upstream Codex maintains monotonic millisecond timestamps for thread ordering and recency. `recency_at_ms` is the best built-in sidebar revision signal; `updated_at_ms` tracks output/file mtime style updates.
- Upstream `thread/read` trusts `rollout_path` for history after checking it still resolves to the requested thread. It does not expose a cheap transcript hash in the app-server API.
- Conclusion: invalidation should use a computed app-side fingerprint over thread-list metadata, plus live app-server frames. Do not wait for an upstream hash that does not exist today.

## External research

- Dioxus `SuspenseBoundary` can group async resources and show a fallback while any child resource is suspended. It also supports child-specific loading placeholders through `with_loading_placeholder`.
- Dioxus fullstack HTML streaming can send an initial skeleton and fill pieces later, but it is mainly SSR/TTFB-oriented and adds complexity. It is not the first fix for this client-driven app-server UI.
- `dioxus-provider` offers SWR, TTL, refresh, mutations, and invalidation, but its docs mark it as in active development. Treat it as a spike, not the default architecture.
- `dioxus-client-storage` offers LocalStorage, SessionStorage, and IndexedDB hooks for Dioxus. It is useful if thread-body snapshots move to IndexedDB, but current sidebar list caching does not need it.
- Official Dioxus components are already close to the repo dependency shape (`dioxus-primitives` from the Dioxus components repo). First check whether a local/importable Skeleton primitive exists for our pinned commit; otherwise build small local skeleton components with existing Tailwind classes.
- `skeleton-rs` supports Dioxus/Yew/Leptos and animation/delay/visibility behavior. It is an optional fallback if local skeleton CSS becomes too bespoke.

Source links:

- Dioxus Suspense: https://dioxuslabs.com/learn/0.7/essentials/basics/suspense/
- Dioxus streaming: https://dioxuslabs.com/learn/0.7/essentials/fullstack/streaming/
- Dioxus Components: https://github.com/DioxusLabs/dioxus-components
- dioxus-provider: https://docs.rs/dioxus-provider
- dioxus-client-storage: https://docs.rs/dioxus-client-storage
- skeleton-rs: https://docs.rs/skeleton-rs/

## Recommended design

1. Replace raw sidebar cache with a versioned envelope:
   - `schema_version`
   - `saved_at_ms`
   - `list_revision`
   - `source_provider` or configured provider id if available
   - `conversations`
2. Compute `list_revision` locally from cheap metadata:
   - max `recency_at`/`updated_at`
   - conversation count
   - first N thread ids plus `updated_at`, `status`, `title`, `preview`, and `cwd`
   - use a deterministic helper in Rust, not ad hoc string joins in components
3. Keep backward compatibility with the current raw `Vec<ConversationSummary>` cache for one release.
4. On startup:
   - paint cached sidebar immediately
   - start `thread/list` immediately
   - compare computed revision when fresh data arrives
   - only replace/persist when revision or list contents changed
5. Keep live-frame overlay as the fastest path:
   - every locally applicable thread-list frame updates the signal and cache
   - live frames should update the envelope revision too
6. Add a small selected-thread snapshot cache only if measured `thread/read` is a visible bottleneck:
   - prefer IndexedDB for this, not `localStorage`
   - cache by `thread_id`
   - envelope includes `thread_id`, `updated_at`/`recency_at` at read time, title/status/cwd, turns, and schema version
   - invalidate on selected thread mismatch, newer sidebar timestamp, `turn/started`, `turn/completed`, archive/delete, or failed deserialization
7. Split first-screen loading:
   - sidebar skeleton rows when neither memory nor persistent cache exists
   - conversation skeleton blocks when a selected thread is known but `thread/read` has not resolved
   - keep centered composer for true new-chat/empty idle state
8. Do not add `dioxus-provider` as the first implementation. The current Dioxus `use_resource` plus a small typed cache module is lower risk and easier to test.
9. Do not add `dioxus-client-storage` until there is a real IndexedDB need. For the sidebar envelope, existing `web_sys::Storage` is enough.

## Implementation tasks

1. Add a `thread_cache` module or flat helper section with:
   - `ThreadListCacheEnvelope`
   - `THREAD_LIST_CACHE_SCHEMA_VERSION`
   - `conversation_list_revision`
   - `load_thread_list_cache`
   - `save_thread_list_cache`
2. Keep the old `codex-fast-ui.conversations` key initially, but store the envelope. Loader accepts old raw arrays and rewrites as envelope on next save.
3. Add regression tests:
   - old raw cache parses
   - invalid JSON returns empty cache
   - revision changes on title/status/updated_at/count/newest ids
   - live frame application persists the updated list and revision
   - cached overlay still wins over stale server list
4. Add UI loading state inputs instead of inferring everything from empty vectors:
   - `threads_loading`
   - `thread_loading`
   - maybe `had_cached_threads`
5. Add local skeleton components:
   - `SidebarSkeletonRows`
   - `ThreadSkeleton`
   - optional `ComposerSkeleton` only if models/project metadata blocks interaction
6. Reuse existing Tailwind palette and dimensions. Skeletons should preserve layout and avoid text labels explaining loading.
7. Verify with focused Rust tests first:
   - cache helper tests
   - shell loading/skeleton state tests
   - existing live-frame tests
8. Then run the live-submit E2E only if the work touches streaming/selection behavior.

## Open questions

- Does the app-server expose provider id/config cheaply enough to include in the cache envelope? If not, omit it until a concrete stale-provider bug appears.
- Should sidebar cache be scoped by current user/CODEX_HOME if this UI is used against multiple app-server homes? Current browser cache key is global per origin, so a server-home switch could show wrong cached conversations until fresh list arrives.
- Is full thread-body caching worth the privacy and storage complexity? Measure `thread/read` latency first.
- Can the pinned `dioxus-primitives` commit provide a skeleton component through the existing dependency? If not, local CSS skeletons are likely enough.

## Non-goals

- Do not invent a persistent thread hash in Codex DB without upstream coordination.
- Do not cache full transcript bodies in `localStorage`.
- Do not replace app-server live events with polling.
- Do not add a broad state-management/cache crate before the local helper approach is measured.
