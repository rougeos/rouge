---
id: T2395
title: Icon grid: the items are there in the first frame
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T14:09Z
parent: T777
---

## Goal

The icon grid does not know its width until it has been drawn once. So a folder that opens as large icons is empty for one frame, and icons follow a window's new width a frame or two late.

It is the library's one component that is left out of the rule that the first frame is the settled one.

To do: the framework's core lays the lines out itself, from the items' width and the room there is, and the grid's invisible ruler goes.

## Done when

- [ ] A folder shown as large icons has all its items in its first frame, at any width
- [ ] A window that is made wider or narrower moves its icons in the same frame, with no frame of an old arrangement
- [ ] The icon grid's entries are judged by the first-frame check like all others
