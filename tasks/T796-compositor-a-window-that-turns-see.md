---
id: T796
title: Compositor: a window that turns see-through keeps its opaque look, for programs that draw in shared memory
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T12:16Z
---

## Goal

With a graphics card, a window that sends an opaque picture and then a see-through one of the same size, both through shared memory, stays drawn opaque: the compositor's library reuses the texture with its old 'no transparency' mark. Windows drawn by a graphics card do not go through that code. Found in T563.

The fix is in the library our compositor is built on, so it is a change we would carry, on the list in desktop/compositor/docs/upstream.md.

## Done when

- [ ] The case is a check that fails today and passes
- [ ] The change is carried the way the project carries changes to someone else's source, with its row on the list
