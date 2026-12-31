---
id: T2917
title: Sessions: what comes back to a window is read at the width it was printed in
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T09:57Z
parent: T2916
---

## Goal

A Terminal window that was resized, closed and opened again shows its rows broken: prompts far to the right, and empty rows between commands (T2916).

The session keeps what the program printed, but not how wide the window was at the time. The window reads all of it again at one width, so whatever was printed at another width lands in the wrong place.

The sizes are kept in order with the output and are told to the window as the output comes back, so that it ends up where it was. A Terminal that does not know this gets what it gets today.

## Done when

- [ ] Output printed at three widths comes back with each size at its place, and a real terminal engine then shows the same screen as the one that never closed
- [ ] A window that does not ask for the sizes gets exactly what it gets today
- [ ] Dragging a window's corner for minutes does not push the history out

## Log

- 2026-12-31T09:57Z started
- 2026-12-31T09:57Z Plan: the holder keeps each size in order with the output and tells them in the replay to a window that asks (branch base/session-sizes, local).
