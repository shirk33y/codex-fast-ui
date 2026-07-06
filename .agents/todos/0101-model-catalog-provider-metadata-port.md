# Model Catalog Provider Metadata Port

## Source
- `/var/home/shirk3y/stuff/opencodex/src/codex-catalog.ts`
- Key functions: `applyProviderConfigHints`, `catalogHintsFromProviderConfig`, `catalogHintsFromModelsApiItem`, `fetchProviderModels`, `applyCatalogModelMetadata`

## Goal
Port the useful parts of OpenCodex model/provider catalog synthesis into fast-ui Rust code so the model selector is not limited to a thin app-server list plus one local fallback.

## Scope
- Preserve provider/model metadata returned by app-server or config hints.
- Track context window, supported reasoning efforts, model display name, wire model id, provider caps, and modality hints where app-server exposes them.
- Merge static provider hints with live app-server model data without hiding unknown models.
- Keep `opencode-zen/big-pickle` as fallback only when no real catalog is available.

## Acceptance
- Rust tests cover model merge/default selection.
- Rust tests cover provider fetch/list failure fallback.
- Composer still submits the correct wire model id.
- Unknown app-server models remain selectable with stable labels.
