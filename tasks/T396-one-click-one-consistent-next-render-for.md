---
id: T396
title: One click, one consistent next render for live SQLite queries
status: in-progress
owner: live-query agent
area: kit
created: 2026-12-22
updated: 2026-12-22T03:35Z
parent: T391
---

## Goal

The owner, 2026-12-21

“The sync part is really important, as it gives UI apps a much better feel when everything updates in a single cycle after a click.”

Every database-backed app needs the first render after a successful local commit to read the new state throughout the window (D41, D70). Identical live reads share their work automatically.

A small check can mount two controllers reading the same ordered list and another reading a count. A click inserts two rows in one transaction. Capture the very first render after commit and the first resulting frame. Polling for the final value can miss a stale or mixed frame.

## Done when

- [ ] The click publishes once after the commit. Both lists and the count reflect both inserts on the next render. No stale or mixed result is presented while waiting for a later refresh.
- [ ] The two identical mounted reads issue one initial query and one rerun for the commit. Count actual SQL reads separately from React render counts.
- [ ] Rollback exposes no changes. A new reader mounted across a commit sees the current result, and unrelated writes leave the list alone.

## Log

- 2026-12-22T03:35Z started
- 2026-12-22T03:35Z assigned: live-query agent
- 2026-12-22T03:35Z Given by the coordinator to the agent that has T394 and T393, on the same branch: first as an acceptance check at two levels (a unit test that counts SQL runs apart from renders, and a behaviour check in a real window that reads the first frame presented after the click), a fix only if the check finds a fault. From the source, a commit publishes once and every changed query is re-run before any reader is told; the check is what says the frame agrees.
