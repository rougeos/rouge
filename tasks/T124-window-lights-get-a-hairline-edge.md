---
id: T124
title: Window lights get a hairline edge
status: done
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T02:20Z
---

## Goal

The owner, 2026-12-18, on the canvas entry "Edges: before and after": "Let's do the stronger edge on the close light on the title bar, and that's it for now."

The lights of a window's title bar get the proposed hairline edge (border-hairline border-line-2);

the entry's other six rows (field, checkbox, radio, switch track, segmented track, inactive title) stay as they are, not adopted.

## Done when

- [x] WindowFrame's lights draw the edge; the entry marks the row adopted
- [x] The workflow run read, landed on main, and looked at in a picture from the Mac's renderer

## Log

- 2026-12-18T01:52Z started
- 2026-12-18T02:20Z checked: WindowFrame's lights draw the edge; the entry marks the row adopted
- 2026-12-18T02:20Z checked: The workflow run read, landed on main, and looked at in a picture from the Mac's renderer
- 2026-12-18T02:20Z done

## Result

A window's three lights draw a hairline edge, active and inactive; the edges entry marks the row adopted and its six other rows are unchanged.

Run 50205580668 on the combined tree read (16 of 16 jobs passed), landed on main (333ab45), and the Window controls entry rendered from main on the Mac's renderer and looked at: the edge shows on the gray inactive lights clearly and on the accent ones faintly.
