---
id: T077
title: Text area: a growing area clips to its box at its most lines
status: in-progress
owner: components agent
area: kit
created: 2026-12-17
updated: 2026-12-17T21:28Z
parent: T016
---

## Goal

Found while fixing T016: in the entry Text area: growing, the area at its most lines draws the next line below its box instead of clipping it (it did so before the inset fix too). The area clips to its box and scrolls inside; the caret's line stays in view while typing past the last line.

## Done when

- [ ] No ink below the box at max lines plus one, held by a check on drawn frames at both scales.
- [ ] The caret's line is inside the box while typing past the last line, held by a check.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T21:27Z started
- 2026-12-17T21:28Z Cause found, ours: the renderer never clips a text input's own text (paint/content/clip.rs text_clip returns None for any input) and has no vertical scroll inside a text input; its growing field is auto_grow (el/input.rs: the input inside a scroll viewport, max_h on the viewport). Our backend (backend-rune view.rs, Kind::Input) gives the bare multi-line input min_h/max_h, so at its most lines the text simply runs past the box. Fix in the backend: a multi-line input goes inside a scroll viewport.
