# Framework decision: Dioxus 0.8 alpha

Both Leptos and Dioxus are fine-grained reactive Rust frontend frameworks.
Both can reuse `codex-app-server-protocol`. This decision was revisited after
the scope expanded from "fast web UI" to "mobile + desktop app from one
codebase." That changes the answer.

## Decision

Use **Dioxus 0.8.0-alpha.1** for `codex-fast-ui`.

The project previously used Dioxus 0.7.9. Do not downgrade back to 0.7.9 as a
general troubleshooting step: the 0.8 alpha upgrade fixed issues in the current
dev/runtime path, even though it still carries alpha-version risk.

Leptos is still the better pick for a browser-only renderer. It has slightly
better raw web performance and the strongest web-only ecosystem. But Leptos is
browser-first by design: mobile and desktop mean wrapping the web app with
Tauri. Tauri desktop is strong, while Tauri mobile is still the fragile part
of that stack.

Dioxus owns the full cross-platform path: web, desktop, iOS, Android, server
functions, official primitives, and an experimental native renderer. It is less
mature than Leptos for pure web, but better aligned with the product shape we
want. Tailwind is intentionally handled by project scripts rather than relying
on framework magic.

## Decision matrix

| Criterion | Leptos + Tauri | Dioxus |
|---|---|---|
| Best role | fastest web UI wrapped in Tauri | one Rust app across web/desktop/mobile |
| Web performance | best in class | close second after the signal rewrite |
| Desktop | Tauri shell | first-class `dx serve --platform desktop` |
| Mobile | Tauri mobile shell | first-class `dx serve --platform ios/android` |
| Native renderer path | none | Dioxus Native / Blitz, experimental WGPU renderer |
| Bridge backend | separate Axum bridge | Dioxus server functions can host bridge logic |
| Tailwind | normal web setup | project-managed Tailwind CLI |
| Component library | external ports / custom | official Dioxus Primitives |
| Virtual list | third-party crate | official `VirtualList`, currently 0.7/browser-only |
| Fork base | `wasm-knowledge-chatbot-rs` | `kalosm-chat` |
| Risk | Tauri mobile maturity | Dioxus mobile/native maturity |

## Dioxus pros

- One framework and one CLI for web, desktop, iOS, and Android.
- Dioxus Fullstack server functions can replace the standalone Axum bridge.
- Official `dioxus-primitives` has the hard UI primitives we need, but its
  current `VirtualList` targets Dioxus 0.7 and uses a JavaScript DOM bridge. It
  is useful for the web renderer, not a drop-in Blitz/native optimization.
- `dx components add <name>` gives shadcn-style styled components that can be
  copied into the app and restyled for Codex.
- Dioxus Native / Blitz gives a future escape hatch away from webviews.
- The 0.8 alpha path is the current working version for this repo.
- `kalosm-chat` remains a useful Dioxus chat reference, but this repo should
  follow its own current Dioxus version and dev constraints first.

## Dioxus cons

- Smaller ecosystem than Leptos for browser-only apps.
- Mobile production evidence is still thin. Rust mobile is not as mature as
  Swift/Kotlin/React Native/Flutter.
- Dioxus Native / Blitz is experimental. Treat the web path as the default dev
  and shipping path until native layout and performance catch up.
- The Leptos fork base is more complete as a generic chat shell, so choosing
  Dioxus means rebuilding more UI.
- Blitz/native still needs explicit handling for clipboard and drag-and-drop
  behavior. Do not assume those interactions exist just because the renderer
  launches.

## Native performance packages

- Keep `dioxus-native` and `dioxus-native-dom` on the same Dioxus version. The
  current `incremental`, Vello, system-font, and frame-time features are the
  relevant native performance controls already in use.
- Do not add `dioxus-nox-virtualize` to the 0.8 app: version 0.13.2 pins Dioxus
  0.7.4.
- Do not use `dioxus-recycle-list` for Blitz/native: version 0.1.0 depends on
  `dioxus-web`, `web-sys`, and browser DOM geometry.
- Re-evaluate the official `dioxus-primitives::VirtualList` after it supports
  Dioxus 0.8 and exposes a native measurement/scroll adapter. Until then, native
  long-thread virtualization needs a project-owned adapter around Blitz node
  metrics rather than a package install.

See [blitz-caveats.md](blitz-caveats.md) for the current fallback plan.

## Leptos + Tauri pros

- Fastest Rust web renderer.
- Stronger web examples and more obvious browser-only patterns.
- `wasm-knowledge-chatbot-rs` is a better ready-made chat UI base.
- Tauri desktop is proven and lightweight.

## Leptos + Tauri cons

- Mobile depends on Tauri mobile, which is still the weakest part of Tauri 2.
- Leptos has no native renderer path and is not trying to become one.
- The app would have two major moving parts: Leptos web app plus Tauri shell.
- The codex app-server bridge stays as a separate backend service instead of
  becoming a Dioxus server function.

## Evidence checked

- This repo currently pins Dioxus `0.8.0-alpha.1` in `Cargo.toml`.
- Dioxus `0.8.0-alpha.1` synchronizes Dioxus Native with Blitz
  `0.3.0-beta.1` and updates `anyrender_vello_hybrid`, fixing the incompatible
  native dependency graph from `0.8.0-alpha.0`. See the
  [release notes](https://github.com/DioxusLabs/dioxus/releases/tag/v0.8.0-alpha.1).
- Earlier research found Dioxus 0.7.9 as the stable release line, but 0.7.9
  caused problems in this project and should not be restored without a targeted
  regression proving 0.8 is the cause.
- Dioxus release notes and roadmap: signal rewrite, Dioxus Native / Blitz,
  WASM splitting, server functions, and official primitives.
- `DioxusLabs/dioxus-components`: official primitives, including `VirtualList`.
- `floneum/kalosm-chat`: useful Dioxus chat reference, small enough to
  understand and reuse selectively.
- Tauri 2 desktop is stable, but public mobile feedback and issues still show
  iOS/Android friction.

## Final recommendation

Stay on Dioxus, with the web path as default and Blitz/native as the secondary
renderer. Keep Leptos only as the fallback if the product scope returns to
web-only.
