---
id: T3193
title: Compositor: touch screens
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T06:15Z
---

## Goal

A computer with a touch screen can be used with the fingers.

Today the compositor gives apps a keyboard and a pointer only. A touch counts as somebody being there, and nothing else comes of it.

From T3181, for when it is built: a press that travels from the empty ground of the icon grid, or from a table's row past its name, selects. In the renderer a finger on such an element drags it and does not scroll. So the selecting has to be kept to the mouse and the touchpad, probably where the framework hands on the press (kit/crates/backend-rune/src/range.rs). None of this has been tried.

Not placed in the plan yet: none of our test machines is known to have a touch screen.

## Done when

- [ ] A finger presses, scrolls and drags in our apps and in other makers' apps, checked in the compositor on both processors
- [ ] A finger on a list, a table or the icon grid scrolls it and never sweeps a selection, with a check in the parts icon-grid and table-sweep
- [ ] Looked at on a real touch screen
