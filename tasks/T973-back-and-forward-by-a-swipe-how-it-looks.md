---
id: T973
title: Back and forward by a swipe: how it looks (design round)
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T18:49Z
---

## Goal

How a sideways swipe that goes back or forward looks, chosen by the owner in the canvas.

The design is written (kit/docs/proposals/back-swipe.md, T548): two fingers sideways run the same Back and Forward commands as the mouse's buttons, only when nothing under the pointer can scroll that way, and only when the fingers lift.

Three looks to compare, on a page that really goes back and forward: an arrow that comes in at the window's edge, the page following the fingers with the page before it underneath, and the page giving a little with the arrow in the gap.

## Done when

- [ ] One entry in the canvas with the three looks behind a switch, that answers two fingers on a touchpad, over an area that scrolls sideways and one that does not
- [ ] Posted for the owner with the three questions of the design: the look, the distance, and whether it is on by default
- [ ] The owner's choice is in the design, and the building of it is a task

## Log

- 2026-12-23T18:43Z started
- 2026-12-23T18:49Z A first version is on kit/t973-back-swipe, two entries in the canvas under Prototypes/Back and forward. Nobody has seen it drawn yet: a hosted run is trying it.
  - One entry is to try with two fingers: the three looks behind a switch, over a window with five places and a row of cards that scrolls sideways; under it, sliders for the distances and what the last swipe was. The other shows the looks held still, halfway and where lifting counts.
  - The strokes could not be read from TSX, so the backend has a small prototype part: it decides at the first movement whether a stroke scrolls or swipes, as the design says. It is marked as a prototype and is not meant to land as it is.
