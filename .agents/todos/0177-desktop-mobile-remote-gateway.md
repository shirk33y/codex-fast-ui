# TODO: desktop-to-phone remote gateway

Status: discovery

## Problem

Expose a running desktop Codex Fast UI instance to a phone browser through a
secure, pairing-based HTTPS endpoint. Closing the mobile PWA must not interrupt
the desktop app-server or its active turns; reopening the PWA must reconnect to
the same desktop session when that desktop is still running.

This work is deliberately outside v0.2.0. The PWA/Push release requires a
stable HTTPS origin, but it does not select or ship this remote-access mechanism.

## Decisions required before implementation

1. Public, authenticated access through a managed relay, or tailnet-only access
   through Tailscale Funnel/Serve.
2. Whether closing the desktop window keeps a tray/background gateway alive, and
   the explicit user action that stops it.
3. Stable per-device hostname/domain ownership and certificate lifecycle.
4. Storage for device credentials, pairing secrets, VAPID material, and revocation
   state.
5. Threat model for QR leakage, replay, stolen phones, local-network exposure,
   rate limiting, and app-server permission prompts.

PeerJS/WebRTC is not the primary candidate: it needs a signaling server, may
need TURN for symmetric NATs, and is unsuitable as the durable public origin
needed by a PWA and Push subscription.

## Intended contract

- The desktop listens only locally; the gateway exposes no arbitrary local ports
  or filesystem access.
- Pairing is initiated by the desktop and delivered via a short-lived QR/link.
- The endpoint has a stable HTTPS origin while the desktop gateway is enabled.
- A paired browser receives a revocable, least-privilege device credential.
- Mobile disconnect, backgrounding, or PWA termination never stops the desktop
  process or cancels a running turn.
- The desktop owner can view paired devices, revoke one, rotate all credentials,
  and stop exposure immediately.

## Acceptance criteria

- A phone can pair through QR, reconnect after closing/reopening its PWA, and
  access only the intended Codex UI/API surface.
- An unpaired browser, expired QR, replayed pairing URL, and revoked device are
  rejected without leaking thread metadata.
- The app-server receives one authenticated session per active device and keeps
  operating when every phone connection disappears.
- Reconnection after Wi-Fi/mobile-network changes preserves an active desktop
  turn and resumes the UI without duplicating a prompt.
- Gateway stop/revoke takes effect promptly and leaves no public listener,
  reusable token, or stale DNS route.
- Audit logs expose pairing, revoke, start/stop, and denied access without
  recording prompts, completion text, or secrets.

## Test method

- Unit-test token expiry, single-use pairing, device revocation, origin checks,
  reconnect state, and redaction.
- Integration-test the local gateway against the fake app-server with separate
  paired/unpaired clients; use a disposable database and never the user DB.
- Run a tunnel-provider contract test on an isolated account/project: HTTPS,
  WebSocket streaming, reconnect, DNS/certificate readiness, and immediate
  shutdown. Store only sanitized traces in `.agents/artifacts/`.
- Manually test iOS and Android over Wi-Fi, cellular handoff, lock/unlock,
  PWA termination, desktop-window close, explicit gateway stop, and revoke.
- Perform a focused security review before any public deployment, including QR
  theft/replay, CSRF, origin confusion, SSRF, rate limiting, and permission
  request handling.

## Research references

- Cloudflare Tunnel: https://developers.cloudflare.com/tunnel/
- Tailscale Funnel: https://tailscale.com/docs/features/tailscale-funnel
- PeerJS signaling and TURN constraints: https://peerjs.com/client/faq
