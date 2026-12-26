---
id: T1771
title: Tell Files when a saved window can no longer be restored
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T20:05Z
parent: T1678
---

## Goal

The installed Files database retained 47 windows on a test computer. Explicit close already retires a window. For other cases Files needs to distinguish a placement the desktop can still offer from one it has forgotten.

T1678 gives an example. Accept the offer just before day seven and end the session before Files receives it. On day eight the placement may still belong to a pending offer. An empty launch and the age of the row cannot establish retirement.

## Done when

- [ ] Provide a supported way to check saved placements after T1509, or document an existing equivalent. Distinguish a known retirement from an unanswered or delayed check, including a restore set aside across sessions.
- [ ] Show how Files should preserve placements that are still loading or held and identify a retired placement that can no longer be delivered. Give Apps an example and the limits of the guarantee.
