---
id: T2842
title: Scrolling: what a program brings into view comes with movement
status: in-progress
owner: t2842-reveal-moves
area: kit
created: 2026-12-31
updated: 2026-12-31T05:41Z
parent: T102
---

## Goal

The owner, 2026-12-31, on T102: "Let's make sure the sidebar animates when moving to an out of view thumbnail (let's make it a standard feature of scrollviews to bring an item into view animated when done programmatically. When after a click, it should remain instant)."

An example: in a PDF, scrolling through the pages moves the marked page in the strip of thumbnails. When that thumbnail is out of view, the strip slides to it instead of jumping.

The coordinator's reading, to be told to the owner: the arrow keys stay instant too, since a held key would otherwise run ahead of the picture.

## Done when

- [ ] An item that a program brings into view (a list, a table, a sidebar, a grid, the strip of thumbnails, a scroll area) comes with movement, with nothing for an app to write
- [ ] After a press on an item, the view goes there at once, as today
- [ ] With reduced motion it is at once, and a person who scrolls or presses meanwhile takes over
- [ ] Checks on both processors, red without the change; scrolling.md and a change note say when it moves and when not

## Log

- 2026-12-31T05:33Z started: Started on the 84th build.
- 2026-12-31T05:41Z First build pushed to kit/t2842-reveal-moves: reveals glide on the pin for up-and-down areas; sideways areas need a renderer patch, written under kit/patches/rune/proposed/. Building and checking on hosted jobs next.
