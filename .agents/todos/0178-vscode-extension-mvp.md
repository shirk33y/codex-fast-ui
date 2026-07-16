# TODO: VS Code extension MVP

Status: discovery

## Problem

Provide Codex Fast UI inside VS Code without turning the current web application
into a localhost iframe or replacing its JSON-RPC/app-server behavior. The
extension must work with a local or remote workspace extension host and keep
streaming updates live.

This work is deliberately outside v0.2.0. The previous architectural research
lives in `.agents/plans/0126-vscode-extension-port-plan.md`; this TODO defines
the first shippable vertical slice and its quality bar.

## Intended architecture

- A separate `vscode-extension/` package owns the extension manifest, TypeScript
  extension host, bundling, and `.vsix` packaging.
- Static Dioxus assets load in a `WebviewPanel` through `asWebviewUri` and a
  strict CSP with restricted `localResourceRoots`.
- The wasm UI uses a narrow transport adapter. In the web build it retains
  Dioxus server functions; in the webview it sends JSON-serializable requests
  through `postMessage`.
- The Node extension host owns app-server discovery/launch, JSON-RPC routing,
  cancellation, lifecycle, and streaming event fan-out.
- State needed after a hidden panel or VS Code restart uses webview
  `getState`/`setState` plus `WebviewPanelSerializer`; it does not default to
  `retainContextWhenHidden`.

## MVP acceptance criteria

- The `.vsix` installs in an Extension Development Host and opens from a command
  palette command without CSP or unsafe-resource errors.
- The panel lists fake-app-server threads, selects one, submits a prompt, and
  renders stream updates before `turn/completed` without a page refresh.
- Reopening a panel restores selected thread and draft. Disposing it cancels
  only subscriptions and processes that the extension itself owns.
- The extension observes local/remote extension-host placement and never assumes
  a fixed `127.0.0.1:4500` port.
- Packaging excludes source/cache bloat and includes every wasm, JS, CSS, and
  icon asset required at runtime.
- All automated paths use the fake app-server and never a live user database.

## Test method

- TypeScript unit tests: RPC request/response correlation, timeout,
  cancellation, dispose, stream unsubscribe, and stable error serialization.
- Rust unit tests: web/fullstack transport semantics remain unchanged after the
  adapter extraction.
- Extension Development Host integration test with the fake app-server: open,
  list, select, submit, stream, interrupt, and restore.
- Package smoke: `vsce package`, install the generated `.vsix` in a clean
  profile, then run the same flow.
- Manual Remote-SSH/Codespaces-equivalent check: app-server placement, workspace
  cwd, port collision, restart, and readable error reporting.

## Decisions required before implementation

1. Exact `extensionKind` behavior for local, Remote-SSH, and Codespaces.
2. Whether the extension starts an app-server by default or requires an existing
   one, plus explicit binary-path configuration.
3. App-server process ownership/reuse rules and health-check timeout.
4. Dioxus web build compatibility with a strict VS Code CSP, including its wasm
   bootstrap path.
5. Whether a native VS Code chat participant is a later companion surface or a
   replacement for the panel; it is not part of the MVP.

## Reference

- VS Code Webview API:
  https://code.visualstudio.com/api/extension-guides/webview
