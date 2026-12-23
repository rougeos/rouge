---
id: T1039
title: Compositor: what is under the pointer is found once a motion, whatever the number of windows
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T20:57Z
---

## Goal

What is under the pointer is found by asking each window, from the top, for its place on the screen. Each answer is a search through the list of windows again, so the work grows with the square of their number.

Measured for T664 with 1,000 windows, headless, the compositor's processor time, its frames in it (`headless-check.py --only dialogs_cost`):

- a motion over a window with 1,000 others above or beside it: 3.4 to 5.9 ms;
- a motion over the desktop: 5.6 to 5.8 ms;
- a press and its release on a window under 1,000 of its dialogs: 6 to 8 ms, against 0.5 ms on the frontmost window.

With the windows a person has open it costs nothing that shows. It is work done at every motion, so it is worth making once.

The search is `surface_under` and what it calls in `src/decorations.rs`, and the library's `Space::element_location`. The library is not patched: the list of windows with their places is walked once instead.

## Done when

- [ ] What is under the pointer is found in one walk through the windows, whatever their number.
- [ ] The same figures measured again with 1,000 windows, before and after, on one machine.
- [ ] The check's steps on presses, hovers, frames, popups and held windows are green with both painters.

## Log

- 2026-12-23T20:57Z How sure the cause is: the search in the search is read in the code (`window_hit` in src/decorations.rs asks `element_location` for each window, and that walks the list), and the figures fit it. It was not profiled: do that first.
