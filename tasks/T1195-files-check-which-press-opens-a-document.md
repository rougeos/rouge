---
id: T1195
title: Files — Check which press opens a document after the selection changes
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:05Z
parent: T644
---

## Goal

Kit T1191 captures the last press when Files calls Open. T1054 waits for the new row to render before it submits a document. A possible Quick Look action in T1189 would also need to recheck a file before opening it.

Check the normal controller calls against the proposed Kit behavior. Give Kit a small example if another press can intervene. Keep the registered designs and shipping sources intact.

## Done when

- [ ] Measure when a single row, several selected files and a selected viewer reach the public launch call. Include a changed row, a retired request and the delayed identity check from T1189. Use generated files and a recording launcher.
- [ ] Separate observed call order from assumptions about native focus. Identify any case in which only Kit could preserve the original press and give the smallest example. No live launch or design change.
