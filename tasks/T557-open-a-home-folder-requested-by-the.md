---
id: T557
title: Open a Home folder requested by the desktop in Files
status: queued
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T17:54Z
parent: T117
---

## Goal

Handle a supported folder request from the desktop through the Kit launch interface. Preserve the first Files window’s read-only scope in Home and keep an existing view intact if a request cannot be handled.

Coordinate the request format, focus rules and limits with Kit T486. The visibility of locations outside Home remains a separate OS question (Q31).

## Done when

- [ ] A request for a supported Home folder opens the intended folder on a fresh launch and in a running process without a window.
- [ ] Verify behavior for missing, unsupported and out-of-scope locations, including a request made while another view is open. Show that an unsupported request leaves that view intact.
