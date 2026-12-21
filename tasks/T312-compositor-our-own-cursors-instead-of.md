---
id: T312
title: Compositor: our own cursors instead of the stock arrow
status: queued
owner: compositor agent
area: kit
created: 2026-12-21
updated: 2026-12-21T10:05Z
---

## Goal

On the image, the pointer our compositor draws is its stock arrow (seen in the picture of stage 4's run, 2026-12-21), not our cursor set (D-cursors: SVG cursors of our own, drawn by us, spinners animated at the display's rate).

The compositor draws our cursors: the set under kit/design/cursors, at the output's scale, for the standard cursor shapes a client names (cursor-shape protocol) and for its own grabs; a client's own surface cursor stays allowed where it is not a standard one, as decided.

## Done when

- [ ] Our arrow and the standard shapes drawn by the compositor at 1x and 2x, a check holding it
- [ ] Looked at on the image by the coordinator

## Log

- 2026-12-21T10:05Z assigned: compositor agent
