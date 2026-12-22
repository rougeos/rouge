---
id: T382
title: Compositor: a cursor's hot spot moved by a buffer offset is not followed
status: queued
owner: compositor agent (after T106 lands)
area: kit
created: 2026-12-22
updated: 2026-12-22T01:45Z
---

## Goal

A client may move its cursor's hot spot by attaching a buffer with an offset (wl_surface.offset, or the older attach offsets). Our compositor does not fold that offset into the cursor's hot spot.

So such a client's cursor is drawn shifted when drawn as sent, and compared against its old hot spot by the recognition of T106.

Found while answering the outside reading of T106 (2026-12-22); the same gap exists without the recognition.

Fix: on a cursor surface's commit, fold the offset's delta into the hot spot, for drawing as sent and for recognition alike.

## Done when

- [ ] A check, first seen failing: a client that moves its hot spot by a buffer offset has its cursor drawn where it asked, and is recognized at the new hot spot
- [ ] Landed on main on a green compositor run
