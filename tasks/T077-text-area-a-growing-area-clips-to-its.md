---
id: T077
title: Text area: a growing area clips to its box at its most lines
status: in-progress
owner: components agent
area: kit
created: 2026-12-17
updated: 2026-12-17T21:35Z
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
- 2026-12-17T21:35Z Fix (backend view.rs, multiline_box): a multi-line field is drawn as a scroll viewport (the box: frame, fill, border drawn without taking room, corners, ring as focus-within) holding the input (the padding plus the border's width, the box's least height), so the input keeps the node's key, test id and the box's bounds while its text fits. Snapshot of Text area: growing at scales 1 and 2: the sixth line is clipped, heights unchanged. New check in checks.mjs (a field holding several lines draws nothing in the 14 pt strip below its box): fails on the pictures from before the fix (ink 12 pt tall below the five-line area, light and dark, scales 1 and 2), passes after.
