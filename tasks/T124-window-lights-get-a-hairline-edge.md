---
id: T124
title: Window lights get a hairline edge
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T01:52Z
---

## Goal

The owner, 2026-12-18, on the canvas entry "Edges: before and after": "Let's do the stronger edge on the close light on the title bar, and that's it for now." The lights of a window's title bar get the proposed hairline edge (border-hairline border-line-2); the entry's other six rows (field, checkbox, radio, switch track, segmented track, inactive title) stay as they are, not adopted.

## Done when

- [ ] WindowFrame's lights draw the edge; the entry marks the row adopted
- [ ] The workflow run read, landed on main, and looked at in a picture from the Mac's renderer

## Log

- 2026-12-18T01:52Z started
