# Framework decision: Dioxus 0.7

Both Leptos and Dioxus are fine-grained reactive Rust frontend frameworks.
Both can reuse `codex-app-server-protocol`. This decision was revisited after
the scope expanded from "fast web UI" to "mobile + desktop app from one
codebase." That changes the answer.

## Decision

Use **Dioxus 0.7.9** for `codex-fast-ui`.

Leptos is still the better pick for a browser-only renderer. It has slightly
better raw web performance and the strongest web-only ecosystem. But Leptos is
browser-first by design: mobile and desktop mean wrapping the web app with
Tauri. Tauri desktop is strong, while Tauri mobile is still the fragile part
of that stack.

Dioxus owns the full cross-platform path: web, desktop, iOS, Android, server
functions, built-in Tailwind, official primitives, and an experimental native
renderer. It is less mature than Leptos for pure web, but better aligned with
the product shape we want.

## Decision matrix

| Criterion | Leptos + Tauri | Dioxus |
|---|---|---|
| Best role | fastest web UI wrapped in Tauri | one Rust app across web/desktop/mobile |
| Web performance | best in class | close second after 0.7 signal rewrite |
| Desktop | Tauri shell | first-class `dx serve --platform desktop` |
| Mobile | Tauri mobile shell | first-class `dx serve --platform ios/android` |
| Native renderer path | none | Dioxus Native / Blitz, experimental WGPU renderer |
| Bridge backend | separate Axum bridge | Dioxus server functions can host bridge logic |
| Tailwind | normal web setup | built-in automatic Tailwind |
| Component library | external ports / custom | official Dioxus Primitives |
| Virtual list | third-party crate | official `VirtualList` primitive |
| Fork base | `wasm-knowledge-chatbot-rs` | `kalosm-chat` |
| Risk | Tauri mobile maturity | Dioxus mobile/native maturity |

## Dioxus pros

- One framework and one CLI for web, desktop, iOS, and Android.
- Dioxus Fullstack server functions can replace the standalone Axum bridge.
- Official `dioxus-primitives` has the hard UI primitives we need:
  `VirtualList`, `ScrollArea`, `Collapsible`, `Dialog`, `Toast`, `Tooltip`,
  `Tabs`, `Toolbar`, `DropdownMenu`, and more.
- `dx components add <name>` gives shadcn-style styled components that can be
  copied into the app and restyled for Codex.
- Dioxus Native / Blitz gives a future escape hatch away from webviews.
- Subsecond hot-patching should make UI iteration much faster.
- `kalosm-chat` is a small Dioxus 0.7 chat app by Evan Almloff, a Dioxus core
  developer, and is a credible fork/reference base.

## Dioxus cons

- Smaller ecosystem than Leptos for browser-only apps.
- Mobile production evidence is still thin. Rust mobile is not as mature as
  Swift/Kotlin/React Native/Flutter.
- Dioxus Native is experimental. Treat webview targets as the initial shipping
  path.
- The Leptos fork base is more complete as a generic chat shell, so choosing
  Dioxus means rebuilding more UI.
- Blitz/native still needs explicit handling for clipboard and drag-and-drop
  behavior. Do not assume those interactions exist just because the renderer
  launches.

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

- Dioxus 0.7.9 is current stable on crates.io (May 2026); 0.8 cycle has begun.
- Dioxus 0.7 release notes: Subsecond hot-patching, Dioxus Native / Blitz,
  WASM splitting, Axum-based server functions, built-in Tailwind, official
  primitives.
- `DioxusLabs/dioxus-components`: official primitives, 318 stars, active in
  June 2026, includes `VirtualList`.
- `floneum/kalosm-chat`: Dioxus 0.7 chat app, pushed June 2026, small enough
  to understand and reuse.
- Tauri 2 desktop is stable, but public mobile feedback and issues still show
  iOS/Android friction.

## Final recommendation

Start Dioxus. Keep Leptos only as the fallback if the product scope returns to
web-only.
