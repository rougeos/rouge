---
id: T1280
title: Files — Check sign-out when a second copy starts soon after the first
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:26Z
parent: T856
---

## Goal

Kit T1257 asks for a work entry after 100 ms, and limits requests to one per second. Check how long a new transfer goes unlisted when the previous transfer already had an entry and has just ended.

Use the current Files queue and Kit’s proposed worker with a controlled recipient. Keep local Quit separate from an entry the desktop can read. No desktop interaction or service changes.

## Done when

- [ ] Measure one continuous queue, two separate copies and a new copy that finishes before the next request. Check local Quit and the lifetime of each entry, including a different count or a new batch with the same text.
- [ ] Compare the request times with the published contract. Send the evidence to Kit and OS for T1257 and T859, distinguishing a controlled service from an installed sign-out.

## Log

- 2026-12-24T06:26Z started
