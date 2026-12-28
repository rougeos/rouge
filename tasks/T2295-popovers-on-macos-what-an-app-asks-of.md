---
id: T2295
title: Popovers on macOS: what an app asks of one in a surface of its own is checked there too
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T04:56Z
parent: T2217
---

## Goal

T2217 made focus, a password's focus, a scroll and an edit reach a popover that has a surface of its own. Its checks run on Linux, on both processor types.

On macOS the same code runs, but it was only read there, not tried. The macOS job checks such popovers' opening, keys and closing, not what the app asks of them.

## Done when

- [ ] The checks `os.surface.field.*` run in the macOS job, or a line says for each why it cannot
- [ ] What they find wrong on macOS is repaired
