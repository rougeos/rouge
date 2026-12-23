---
id: T589
title: Files — Measure the first visible folder on a cold start and reopen
status: queued
owner: Files launch agent
area: apps
created: 2026-12-23
updated: 2026-12-23T00:31Z
parent: T117
---

## Goal

Measure from the first window presentation to the first complete, correct folder under the same compositor. Check a normal Home start, a requested subfolder and a reopen after closing the window.

T557 saw a presentation with no rows on main and on the Files branch. Separate any cost this branch adds from work shared with Kit. Keep early close and restart behavior intact.

## Done when

- [ ] Compare interleaved main and candidate runs with the same launch conditions. Report missing frames, first correct rows and median and tail delays.
- [ ] Identify what Apps can change and send Kit a reproducible example for anything that needs framework work.
