---
id: T1808
title: Settings — Follow appearance changes from another window and restore a default
status: queued
owner: Settings appearance agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:07Z
parent: T498
---

## Goal

Kit T1732 gives Settings and the desktop the same source for dark mode, accent, contrast and motion. Use that public source in a private controller to compare two open readers when someone changes one setting or clears it.

Use generated answers. Keep the pending Settings design in T372 and all real preferences unchanged.

## Done when

- [ ] Check all four values, including an explicit false and a return to the default. Show that one edit writes only one key. During a delayed reply, change a different value from the other reader and check what both see.
- [ ] Check a stale handler, refusal, an unavailable service, a lost reply and a fresh reader. Count writes and show what the controller can confirm without resending an edit. Provide a reproducible comparison and limits on an installed desktop.
