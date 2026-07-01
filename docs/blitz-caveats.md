# Blitz caveats and fallback plan

Blitz is a useful native escape hatch, but it is still an experimental renderer
stack. That means we should treat it as an implementation detail, not the place
to bake product behavior into.

## Known caveats

### Clipboard

Clipboard support is not a guarantee of the renderer itself. We need a project
level abstraction so the app can switch between native and webview without
changing UI code.

Possible implementation paths:

- `dioxus-clipboard` for Dioxus-oriented clipboard integration on native.
- `arboard` for direct desktop clipboard access, especially if we need text and
  image support today.
- Webview path can keep using the browser clipboard APIs behind the same
  adapter.

Current choice:

- use a small app-level clipboard module
- back native copy with `arboard`
- keep webview on the browser clipboard API

### Drag and drop

Native drag and drop support is still a moving target. We should not couple core
features to it.

Fallbacks:

- Use a file picker button for the primary upload flow.
- Support paste-to-upload where possible.
- Keep drag and drop as an optional enhancement behind a small adapter.

### Renderer-specific behavior

Blitz/native may differ from webview in areas like DOM-only APIs, browser
storage, and event handling. Anything user-visible should live behind a small
abstraction so the app can keep a single code path.

## Recommended structure

- Keep clipboard operations in one module.
- Keep drag/drop and upload handling in one module.
- Keep renderer selection in one place, so switching from Blitz to webview is
  mostly a dependency and launch change.
- Prefer graceful fallback behavior over hard failures when an API is missing.

## Practical rule

If a feature is essential for the app to function, implement a fallback that
works in both renderers before treating the native path as complete.
