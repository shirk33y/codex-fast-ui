# agent avatars for subagents

## Goal
- Add Codex Desktop-style agent avatars for subagents in the conversation UI and
  side panels.
- Avatars should be larger than the current Desktop reference and readable in
  dense conversation/status layouts.
- Bubble next to each avatar should show a short live status line for the
  subagent role/state, such as `Testing`, `Coding`, `Researching`, or
  `Planning`, and should also support user-prompt/choice states when the user
  needs to enter a value or pick an option.
- Reference screenshot: `.agents/artifacts/0117-agent-avatar-reference.png`.

## Requirements
- Generate a large offline avatar pack with Stable Diffusion or a comparable
  deterministic image-generation pipeline.
- Ship hundreds or thousands of ready-made avatars, not only a tiny sample set.
- Use stable assignment so the same agent identity gets the same avatar across
  reloads and sessions.
- Keep metadata for generated assets: seed, prompt, model/checkpoint, license,
  generation date, and any post-processing step.
- Prefer local bundled assets or an indexed cache; do not block conversation UI
  rendering on runtime image generation.
- Support default/fallback avatars when an agent has no assigned identity yet.
- Compare visual treatment against Codex Desktop before implementation, but make
  the final avatars intentionally larger than Desktop.

## Test scope
- Unit test deterministic avatar selection from agent id/name/path.
- UI regression test that spawned subagents show avatar, label, and status
  line without layout overlap.
- Test missing/corrupt avatar fallback.
- Test sidebar/subagent panel and transcript rendering separately.

## Porting note
- If any code, rendering logic, asset-selection logic, or prompt/metadata schema
  is ported or closely adapted from Codex Desktop, Codex TUI, codex-clients, or
  another upstream project, include a GitHub permalink with repo URL, commit
  hash, file path, and line range in the implementation notes.
