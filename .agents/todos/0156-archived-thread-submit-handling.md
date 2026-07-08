# Archived Thread Submit Handling

Archived threads currently allow composer interaction paths to look submit-ready
even though the app-server will not start a new turn. Handle this explicitly:

- Detect archived/closed/deleted thread status before `turn/start` and `turn/steer`.
- Disable or redirect composer submit for archived threads.
- Show a clear recoverable UI state, such as unarchive/new-chat action, instead
  of clearing the composer without a visible turn.
- Add a regression covering browser/live behavior for submitting on an archived
  existing thread.
