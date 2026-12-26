---
id: T1715
title: Open — Keep the reply with the window that accepted the request
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T15:47Z
parent: T1709
---

## Goal

An Open request can bring the wrong Files window forward when the original closes. T1490 reuses a placement for the first browser after the last one closes. That placement can belong to a different folder by the time Kit answers.

In the Kit window host at 7051073c9, mount P and Q, then close Q. Accept an Open for P on root 1. Before Kit looks up the reply, close P and Activate a new window with placement P. The outgoing reply now names root 3. Without Activate it names P after P has closed.

Preserve Open for an existing browser and for one still being created. T1713 covers the separate question of what was drawn.

## Done when

- [ ] Reproduce the delayed reply with the real window handler and check what the launcher can focus. A replacement must never inherit the original request, including during the wait for a named window.
- [ ] Cover an unchanged target, a closed target, a replacement with the same placement and a cold Open waiting for its first window. Keep normal activation and restore working. Document which reply Files should return.
