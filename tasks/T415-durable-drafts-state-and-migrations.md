---
id: T415
title: Durable drafts, state and migrations across a restart
status: done
owner: draft recovery agent
area: apps
created: 2026-12-22
updated: 2026-12-22T04:21Z
parent: T412
---

## Goal

Review the local SQLite, framework and app behavior against the restart goal. Trace draft edits, recovery, transient controls and safe upgrade failure.

## Done when

- [x] Report gaps, proposed checks and tradeoffs with sources.

## Log

- 2026-12-22T04:16Z started: Tracing local storage and composer state across restarts.
- 2026-12-22T04:16Z Messages uses a single in-memory draft. Changing conversations leaves the text in place and sending targets the new selection.
  - Restoring the selected conversation would also mark it read on mount.
- 2026-12-22T04:16Z The template and canvas use in-memory SQLite. TextArea forwards text changes and submit, with no explicit composition callback in its public props.
  - On the main revision reviewed, transaction and query fixes in T393, T394 and T396 remain branch work.
- 2026-12-22T04:17Z Reported the code paths and proposed checks to the coordinator. Exercise an actual file across termination, failed saves, send retries, stale edits and interrupted upgrades.
  - Source review only. Composition handling still needs a runtime check.
- 2026-12-22T04:17Z checked: Report gaps, proposed checks and tradeoffs with sources.
- 2026-12-22T04:21Z done

## Result

Spec 10 covers the risk of one draft across threads and calls for per-conversation persistence, transactional outbox changes, migration and interruption checks.
