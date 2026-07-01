# Tailwind cloning workflow

Goal: use existing pages as design references, then generate rough Tailwind /
Dioxus component inventories and implementation scaffolds.

## Current best converter

Use `kt474/tailwind-converter` as the baseline converter.

Why:

- Targets Tailwind CSS v4.
- Supports **tokens** mode for idiomatic Tailwind classes.
- Supports **exact** mode for arbitrary values and better visual fidelity.
- Preserves unsupported CSS in a leftover `<style>` block instead of dropping
  rules.
- Has a visual-regression test approach: original vs converted screenshots.

Limitations:

- It converts authored HTML/CSS, not runtime computed styles.
- It does not infer app-level components.
- It does not cluster repeated visual patterns.
- Modern/generated CSS can produce a lot of unsupported output: `lab()`,
  `color-mix()`, alpha hex, system colors, complex selectors, pseudo-elements,
  generated utility selectors, and advanced grid/animation rules.

## Example run

Source:

`~/Downloads/Uberagent - Codex Forks for Opencode.html`

Converter repo:

`~/stuff/tailwind-converter`

Generated outputs:

- `~/Downloads/Uberagent - Codex Forks for Opencode.tailwind.exact.html`
- `~/Downloads/Uberagent - Codex Forks for Opencode.tailwind.exact.report.json`
- `~/Downloads/Uberagent - Codex Forks for Opencode.tailwind.tokens.html`
- `~/Downloads/Uberagent - Codex Forks for Opencode.tailwind.tokens.report.json`

Result summary:

| Mode | Converted | Approximated | Unsupported | Leftover CSS |
|---|---:|---:|---:|---:|
| exact | 956 | 11 | 39085 | 5.9 MB |
| tokens | 468 | 321 | 54516 | 5.9 MB |

Interpretation: the converted HTML is useful, but not enough by itself. The
source contains a lot of generated CSS, so most rules remain preserved CSS.

## Recommended pipeline

1. Convert with **exact** mode for visual reference.
2. Convert with **tokens** mode for reusable Tailwind starting points.
3. Extract runtime style/component statistics from the real page.
4. Feed the converter reports + extractor JSON to an LLM agent.
5. Have the agent produce:
   - design tokens
   - component candidates
   - Dioxus component list
   - Tailwind class variants
   - unresolved CSS list
6. Rebuild manually using Dioxus primitives and Tailwind.
7. Validate with screenshots against the reference page.

## Extractor JSON should contain

A raw computed-style dump is too noisy. The useful artifact is a compact design
analysis JSON:

- `meta`: URL, viewport, title, timestamp.
- `tokens`: colors, font sizes, weights, radii, shadows, spacing values.
- `classStats`: class frequency, class-set frequency, co-occurrence.
- `styleStats`: normalized style signatures with counts.
- `clusters`: near-equal styles grouped by layout, box, type, color, and role.
- `componentCandidates`: guessed components with confidence and examples.
- `tree`: visible DOM tree referencing style/class signatures, not duplicating
  full computed styles on every node.

## Clustering rules

Cluster by facets instead of exact CSS equality:

- layout: display, flex/grid, alignment, gap
- box: padding, margin, border, radius, shadow
- type: font family, size, weight, line height
- color: foreground, background, border with color-distance tolerance
- semantics: tag, role, aria, input/button/link/list/image/card hints
- size bucket: tiny, small, medium, large, full-width

Use tolerance for near matches:

- 1-2 px for spacing and size
- small color distance for equivalent colors
- exact-ish match for layout mode, radius family, and typography scale

## Why this is enough for an LLM agent

The agent does not need perfect Tailwind output. It needs enough evidence to
infer patterns:

- repeated class sets
- repeated style signatures
- near-equivalent buttons/cards/rows
- global token scale
- important layout hierarchy

The converter produces candidate Tailwind classes. The extractor produces the
component/system evidence. The final component library should be authored
manually in Dioxus using Tailwind classes, not blindly copied from converted
HTML.

## Dioxus mapping

Use official Dioxus primitives for behavior, then apply Tailwind styling:

| Pattern | Dioxus primitive |
|---|---|
| dialogs / approvals | `Dialog` or `AlertDialog` |
| collapsible tool blocks | `Collapsible` |
| thread viewport | `ScrollArea` |
| long history | `VirtualList` |
| menus | `DropdownMenu`, `Popover` |
| toolbar actions | `Toolbar`, `Tooltip` |
| mode switches | `Tabs`, `ToggleGroup` |

Do not encode cloned pages as one-off HTML. Encode the repeated patterns as
small Dioxus components with Tailwind variant strings.
