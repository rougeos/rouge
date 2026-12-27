---
id: T2024
title: Title bar: a title uses the free room of a narrow window before it is cut
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T10:09Z
parent: T828
---

## Goal

A narrow window of another maker's app, 160 points wide, is called "Emoji". Our title bar shows "En", faded out, with about 75 points free to its right.

The room that the window's buttons take on the left is kept free on the right too, so that the title is centered in the window. In a narrow window that leaves almost nothing.

The title stays centered while it fits so. When it does not, it moves toward the free side first, and is cut only when that is not enough.

Seen by the base team on the image with the thirty-ninth version.

## Done when

- [ ] In a narrow window a title that does not fit centered stands right after the window's buttons and uses the room up to the edge; it is cut only when that is too little
- [ ] The same in the compositor's title bar for other makers' windows and in the library's own window frame
- [ ] A check at a width where the old rule cuts and the new one does not, seen red first
