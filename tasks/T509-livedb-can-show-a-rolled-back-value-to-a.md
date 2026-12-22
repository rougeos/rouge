---
id: T509
title: LiveDb can show a rolled-back value to a reader created during a write
status: in-progress
owner: t509-livedb
area: kit
created: 2026-12-22
updated: 2026-12-22T13:38Z
parent: T495
---

## Goal

Files T495 reproduced a discrepancy in memory. Begin a LiveDb transaction, update a row, create the first live entry reading that row, then throw.

SQLite rolls back, but the new entry still reports the tentative value. This can outlive the current turn when subscribed. Existing readers created before the write behaved correctly.

## Done when

- [ ] A regression check covers first readers created inside a failed transaction, with and without an active subscription.
- [ ] Reject such reads explicitly or make the next synchronous read match SQLite. Preserve the existing commit and deduplication behavior.

## Log

- 2026-12-22T13:38Z started
- 2026-12-22T13:38Z assigned: t509-livedb
