---
id: T087
title: The canvas can run on React's production build (a switch, off by default)
status: in-progress
owner: first-visit agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:03Z
parent: T075
---

## Goal

Measured under T075 (run 50163353157, hosted runners, accessibility off): React's development build is almost all of dev mode's cost on a first visit, 8 to 10 ms of about 30 on the toolbar screens, 7 to 8 of it in React's render; our own source positions cost 1 to 2 ms; the rest of dev mode nothing measurable. A switch makes the canvas load React's production build while keeping our source positions and hot updates (an edited entry is remounted, so its local state resets; the canvas's own state is kept). Off by default: the owner tries it and decides whether the canvas they review runs that way.

## Done when

- [ ] The switch exists (a setting of the open script and of the canvas), off by default; with it on, a save still updates the canvas without a restart, and the canvas's selected entry, knobs and stage are kept.
- [ ] An entry that throws in that mode is reloaded once on the development build so that the error and its component stack are readable.
- [ ] First visits measured with it on and off on Linux (hosted runners) and off screen on the Mac build, with the numbers.
- [ ] Put to the owner as a choice in the inbox, with how to try it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:03Z started
