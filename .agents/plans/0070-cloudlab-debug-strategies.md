# Cloudlab debug strategies

- Check the remote health first with `scripts/health.sh`.
- If the unit is unhealthy, inspect `systemctl status codex-fast-ui.service`.
- Use `scripts/logs.sh --since '<absolute time>' --tail <n>` for precise journal
  windows; add `--priority warning` when you only want failure signals.
- Verify the deployed paths on `cloudlab1` before blaming the app logic:
  `/opt/codex-fast-ui/bin/codex` and `/opt/codex-fast-ui/web/server`.
- Treat restart loops as deployment failures until the journal proves otherwise.
- When the UI is ambiguous, split empty-state copy into:
  `No conversations yet.`, `Error loading conversations.`, and
  `Conversation failed to load.` rather than one generic prompt.
