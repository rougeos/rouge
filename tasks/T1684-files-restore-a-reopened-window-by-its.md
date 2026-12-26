---
id: T1684
title: Files: restore a reopened window by its desktop ID
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T14:17Z
parent: T1490
---

## Goal

When Files reuses the last closed window’s place, the desktop knows that place by its old ID. The window saves its changes under a fresh key.

Adapt the Files part of T1509 to find the saved window by placement, restore the offered order and acknowledge the launch. Hand the Files change to Kit for integration with T426.

## Done when

- [ ] After a close and reopen, a restart restores the right folder and placement on the first frame. An old controller cannot replace the new row.
- [ ] Check the order of two windows, unknown and repeated IDs, an empty offer, a normal launch and a launch following restore. Keep the transfer controller connected.
- [ ] Kit receives a Files-only change based on main with T1490. Verify the joint changes before closing.
