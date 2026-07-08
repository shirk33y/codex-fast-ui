# UI fixes backlog

Living list of conversation/UI issues to work through. Strike or move items
to `.agents/done/` as they ship.

## Rendering
- [ ] **Investigate conversation rendering (looks weird).** Repro:
  `http://localhost:10000/?thread=019f15ec-7680-7332-8c1d-4e5b524aec59`.
  Tool-call blocks leak as raw bracketed pseudo-tags instead of structured UI:
  example leaked block —

      [external_agent_tool_call: Bash]
      description: Stage keyboard input + e2e test files
      command: git add ...
      [/external_agent_tool_call]
      [external_agent_tool_result]
      (Bash completed with no output)
      [/external_agent_tool_result]

  Suspect `external_agent_tool_call`/`external_agent_tool_result` item types are
  unmapped in `map_payload_to_item` / `map_event_to_item` and fall back into
  agent message text. Compare against `extracted/` desktop render of same thread.
- [ ] **Handle `::git-stage{cwd=...}` / `::git-commit{cwd=...}` directives.**
  Renderer must not leak these as raw text; map to structured actions/cards or
  suppress per parity rules.
- [ ] **Markdown caching investigation.** Trace where markdown output is cached
  and whether lookups block streaming render. Consider IndexedDB-backed cache or
  a Dioxus persistent-caching library.

## Layout / polish
- [x] **Install `codey-logo.png`** (header/sidebar/empty state).
- [x] **Align thread title in header** with a document icon, larger left-aligned
  title text, and the same anchored 3-dot archive menu content used by sidebar
  conversation rows.
- [ ] **Improve navigation chips (left rail).** Minimized rail should look like
  slim vertical turn markers beside the conversation column. On hover/focus,
  show a compact dark popup with the target turn title (first words of the user
  message) plus small metadata/action hints. The minimized rail and popup must
  never overlap conversation content; reserve layout space when visible, and
  hide the rail entirely when there is not enough horizontal room to display it.
- [ ] **Add copy buttons everywhere (on hover)** for code blocks, command
  output, agent messages, reasoning.
- [x] **Decrease `py` in chat bubble** (user message); changed bubble padding
  from `py-2` to `py-1.5`.
- [x] **Move scroll-to-bottom button above the prompt window**, not inside the
  composer. The whole conversation body scrolls behind the transparent composer
  overlay, content has bottom padding so it is not trapped behind the prompt,
  and the button remains hidden when already at bottom.
- [x] **Sort effort levels by effort** in the composer select.
- [x] **Darker colors (like in Codex).** Diff CSS vars against `extracted/`
  theme; rebuild `public/tailwind.generated.css`.

## Behavior
- [x] **Fix uploads.** Reproduce attachment add + submit; verify
  `params.input[].text`/image shape reaches the app-server on `turn/start`.
- [ ] **"Worked/ed for ..." at the start of a turn, not the end.** Show working
  indicator on turn start; resolve to final duration on `turn/completed` via
  `task_complete.duration_ms`.
- [ ] **Ensure status line is always there** (idle included) to avoid reflow.
- [ ] **Response-ready indicator on thread sidebar** for freshly completed,
  unselected threads; clears on view.
- [ ] **Fix jumping scrollbar while dragging** during a live streaming turn.
  Check turn/item key stability and autoscroll fighting manual scroll.

## Performance
- [ ] **Investigate wasm freeze on switching to short conversation.** Repro:
  `http://localhost:10000/?thread=019f1586-42c0-76d1-8d62-5c89214c4687`.
  Profile `thread/read`, snapshot seeding, and re-render cost; look for O(n^2)
  over items or pathological markdown render.
