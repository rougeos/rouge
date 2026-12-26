---
id: T1713
title: Files — Confirm that a particular window presented a change
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T15:35Z
parent: T1709
---

## Goal

T1041 asks Files to report shown only after the intended window presents the selected item. T1710 can use the current notification for a single browser. T1709 needs to identify which of two browsers presented it.

In one React commit, window A selects and reveals the measured item while B updates a thumbnail. B can draw first while A is covered. The current batch callback can then resolve with a sequence and time although A has not drawn. The Kit example opens its second window after the reply.

The shared batch behavior is useful for callers timing the first change. Identify or supply a way to await the particular window without waiting for all windows.

## Done when

- [ ] Use two windows changed in the same batch. Check both draw orders, including the non-target drawing while the target is covered. Only the requested window can confirm presentation.
- [ ] Explain what happens on a dropped frame, expiry, close and replacement. A lost window or an unrelated draw must not confirm the selection. Give Apps a small supported example and preserve the ordinary first-window notification.
