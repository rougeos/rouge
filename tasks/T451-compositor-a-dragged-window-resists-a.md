---
id: T451
title: Compositor: a dragged window resists a little where it lines up with another window or the screen's edge
status: in-progress
owner: window snapping agent
area: kit
created: 2026-12-22
updated: 2026-12-22T07:54Z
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

## Log

- 2026-12-22T07:51Z started
- 2026-12-22T07:53Z Research, first pass (public sources only, general searches).
  - macOS has done it since 10.12 Sierra (2016): against other windows' edges on both axes, the menu bar, the top of the Dock and the screen's sides; Option held passes; a fast drag passes; resizing an edge stops at an adjacent window's edge too.
  - Sources: Apple's Mac Help (Move and arrange app windows), TidBITS 2016, OSXDaily 2016, MacMost 2022, TidBITS Talk 2026.
  - No source gives the numbers (travel held, the speed that passes): only forum hearsay. Asked the coordinator whether to measure on the macOS test VM.
- 2026-12-22T07:54Z From the agent's reading (its message, 2026-12-22T07:54Z): macOS has done this since 10.12. Edges of other windows on both axes, the menu bar, the Dock's top and the screen's sides; holding Option passes freely; a fast drag passes; resizing an edge stops at a neighbor's edge too.
  - No source gives the numbers (the travel held, the speed that passes), nor whether edges in line count as well as edges that meet.
  - The coordinator allowed a measurement from outside on the macOS test machine: the agent's own two windows, synthetic pointer steps, the window's place read through the public window list.
