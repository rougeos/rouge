---
id: T552
title: Keep Files ready after its last window closes
status: queued
owner: Files lifetime agent
area: apps
created: 2026-12-22
updated: 2026-12-22T17:35Z
parent: T117
---

## Goal

Use the Kit lifetime support in T486 for Files. Keep the cache and its bounded watches alive after the last window closes, without retaining a closed window in SQLite. Preserve the approved T484 design and D501 quit behavior.

Measure the first visible rows after a folder changes with no window open. Test against generated Linux folders. Separate the in-process test from a real second launch as Kit adds that support.

## Done when

- [ ] Windowless start and last close retain a live listing. A close retires only its own key, and quitting with a window preserves its view.
- [ ] A reopened window shows the changed listing on the first presented frame. Record median and p95, memory and watch counts, and keep a regression check.
- [ ] Check a second launch through the Kit activation path after T486 step 2, including quit and session end.
