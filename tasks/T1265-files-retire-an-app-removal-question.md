---
id: T1265
title: Files — Retire an app removal question when its selection goes away
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:52Z
parent: T771
---

## Goal

T1263 showed that checking just the latest rendered row can preserve a confirmation after an app disappears and comes back. Connect the existing Files list and removal model so each explicit selection and the first loss of the selected app retire earlier readings.
Keep this nonvisual. Use a supplied reader and simulated recipient. Do not add any path to real removal or erasure or open the preview.

## Done when

- [ ] Use the current canonical row and a fresh installed list. Cover a removal and return inside one render, selection A to B to A, a delayed list, two identical names, hidden and system apps, an unavailable list, a changed branch and unmount. A stale answer cannot reach the recipient.
- [ ] Keep launching independent of inventory and avoid background service calls when no removal is requested. Check Files types, controller structure, launch and removal tests. Identify remaining service, design and delivery work.

## Log

- 2026-12-24T05:52Z started
