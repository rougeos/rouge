---
id: T087
title: The canvas can run on React's production build (a switch, off by default)
status: in-progress
owner: first-visit agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:21Z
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
- 2026-12-17T22:11Z Built (uncommitted, branch kit/t087): KIT_REACT_BUILD=production loads React's production build in dev mode (dev-worker preloads react, the reconciler and scheduler with NODE_ENV=production, then sets it back, so our packages keep source positions); health.react says which build Node loaded; a save in that mode re-runs the saved module and its importers and the canvas loads its entries again (the shown entry remounts; entry chosen, knobs and stage kept); an entry that throws shows the component stack React hands the boundary. open-mac/open take --react production. kit-canvas dev passes args after -- to the backend, so the Mac can run it off screen. Build machine: the new conformance group react-production passes (3 checks: build loaded, component save 57 ms and entry save 61 ms to the tree with stage kept, error components listed). A save of Button.tsx under packages/components remounts 21 modules in 0.14 s, same as Fast Refresh (0.13 s).
- 2026-12-17T22:21Z Pushed kit/t087 (on top of kit/t075-load), run 50171691619. Mac off screen (tests/bench/react_build_mac.sh, 3 runs): first visits dev -> prod median ms BigListScreen 55.6 -> 16.6, BigListTemplateScreen 44.8 -> 21.6, BarInsets 30.3 -> 15.5, Compare 25.4 -> 13.5, BounceLists 24.3 -> 18.4, Bar 21.7 -> 19.7. Reloading a failed entry on the development build not done (one React build per process: a thread restart under a live window); the stage shows React's component stack instead. Seen on the build machine, not from this change: canvas-control.health.assistive read true once in three runs (and health.recovers once), with the session off: something turns the window's accessibility on mid-run there; passes on the runners.
