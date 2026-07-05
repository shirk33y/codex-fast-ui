---
priority: high
effort: m
status: blocked
next_candidate: true
---

# Musl linux64 executable build

## Context

`scripts/build-executable.sh` was added to build a linux64 musl native UI
binary with target `x86_64-unknown-linux-musl`, and `scripts/publish-executable.sh`
installs the built artifact.

## Current blocker

The first real musl build installs the Rust target and starts compilation, then
fails in `openssl-sys`.

Observed dependency path:

```text
openssl-sys
native-tls
reqwest
blitz-net
dioxus-native
codex-fast-ui
```

The app-server connection is local `ws://`, so this may not need native TLS for
our current executable path. The blocker is likely `dioxus-native`/`blitz-net`
pulling `reqwest` with default native TLS features.

## Next steps

1. Check whether `dioxus-native`, `blitz-net`, or `reqwest` expose a rustls or
   no-TLS feature combination that removes `native-tls` for the native build.
2. If not, decide whether to vendor OpenSSL for musl or keep the executable as a
   glibc linux64 artifact until upstream feature flags improve.
3. Verify with:

```sh
scripts/build-executable.sh
```

4. After the build succeeds, verify publish path with:

```sh
CODEX_FAST_UI_PUBLISH_DIR=.tmp/publish-test scripts/publish-executable.sh
```
