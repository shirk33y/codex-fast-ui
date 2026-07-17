# Rich sidebar thread row

Status: discovery

Add a second, compact row beneath thread title for live status and useful
metadata: current activity/status line, estimated completion when credible,
subagent count, and other bounded signals. Keep row stable, truncatable,
accessible, and usable on mobile without clipping the thread menu.

Define data provenance and unknown-state behavior before rendering estimates.
Cover long labels, updating live state, menu hit-testing, and mobile geometry in
the fake-app-server E2E suite.
