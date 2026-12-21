---
id: T160
title: Cursors: the 19 kinds not drawn yet
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T06:54Z
parent: T101
---

## Goal

The cursor set landed for a first version (T101) draws 17 of the 36 kinds of the CSS cursor list: default, pointer, text, crosshair, grab, grabbing, the four two-way resizes, copy, alias, not-allowed, help, context-menu, progress and wait.

The other 19 (move and all-resize, the eight one-way resizes, col-resize and row-resize, all-scroll, no-drop, cell, vertical-text, zoom-in and zoom-out, dnd-ask) are drawn in the same family, by the rules in kit/design/cursors.md, when the framework's cursor work needs them.

The owner, 2026-12-18: the set is "good enough for a v1. We'll tweak again after we get some miles on it."

## Done when

- [ ] The remaining kinds drawn by the rules of the set, hot spots set, on the review page beside the references; the owner has looked
- [ ] Landed on main
