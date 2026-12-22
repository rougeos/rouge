---
id: T451
title: Compositor: a dragged window resists a little where it lines up with another window or the screen's edge
status: in-progress
owner: window snapping agent
area: kit
created: 2026-12-22
updated: 2026-12-22T07:50Z
---

## Goal

The owner, 2026-12-21, using the desktop on the laptop:

"New compositor task: Let's have a little bit of magnetic snapping for windows against other windows, borders. Like what macOS. Magnetic is the wrong word, more like a little resistance when it's aligned with something. Do some research first."

So: while a window is dragged, when one of its edges comes into line with another window's edge or with an edge of the screen's usable area, it holds there for a little of the pointer's travel, then lets go. It does not jump toward the edge from a distance.

Research first: what macOS does (which edges, how much travel is held, whether speed matters, how it is let go, resizing as well as moving), and what other systems do, from public documentation and behavior observed from outside.

Then a proposal with values for the owner, then the build.

## Done when

- [ ] A written study: what macOS does, measured or cited, and what two or three other systems do; what we take and what we leave.
- [ ] A proposal the owner has answered: which edges align (other windows, the usable area, the screen), how much travel is held, what speed or key lets a window pass freely, whether resizing does it too.
- [ ] Built in the compositor's move (and resize, if chosen), as a pure function with unit tests seen to fail first, and a check under the headless compositor with a real drag.
- [ ] The owner has tried it on the laptop; their words recorded here. Checked by the coordinator and on main.
