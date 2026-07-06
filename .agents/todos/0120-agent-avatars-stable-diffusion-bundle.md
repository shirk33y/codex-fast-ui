# Agent Avatars Stable Diffusion Bundle

## Goal

Add agent avatars inspired by Codex Desktop, but larger and more visually rich.

## Requirements

- Compare against Codex Desktop agent avatars before designing the final UI.
- Avatars should be larger than the Desktop version while still fitting the
  fast-ui conversation layout.
- Use Stable Diffusion or a similar local/offline generation pipeline to create
  the avatar set.
- Ship a large pre-generated catalog, ideally hundreds to thousands of ready
  avatars, instead of relying on runtime generation.
- Support deterministic avatar assignment for agents so the same agent identity
  remains visually stable across refreshes and sessions.
- Include sensible fallback avatars when the catalog is missing, corrupt, or not
  yet loaded.
- Document the generation pipeline, prompt strategy, licensing constraints,
  output dimensions, compression format, and how to regenerate the bundle.

## Acceptance Criteria

- UI shows larger agent avatars for subagents/collab agents where applicable.
- Avatar choice is stable for a given agent identity.
- The pre-generated bundle can be validated by an automated test or script.
- Tests cover missing bundle, unknown agent identity, and stable assignment.
- Documentation explains how to generate and update the avatar catalog.
