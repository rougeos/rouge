---
id: T087
title: The canvas can run on React's production build (a switch, off by default)
status: done
owner: first-visit agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:50Z
parent: T075
---

## Goal

Measured under T075 (run 50163353157, hosted runners, accessibility off):
- React's development build is almost all of dev mode's cost on a first visit, 8 to 10 ms of about 30 on the toolbar screens, 7 to 8 of it in React's render;
- our own source positions cost 1 to 2 ms;
- the rest of dev mode nothing measurable.

A switch makes the canvas load React's production build while keeping our source positions and hot updates (an edited entry is remounted, so its local state resets; the canvas's own state is kept).

Off by default: the owner tries it and decides whether the canvas they review runs that way.

## Done when

- [ ] The switch exists (a setting of the open script and of the canvas), off by default;
  - with it on, a save still updates the canvas without a restart, and the canvas's selected entry, knobs and stage are kept.
- [ ] An entry that throws in that mode is reloaded once on the development build so that the error and its component stack are readable.
- [ ] First visits measured with it on and off on Linux (hosted runners) and off screen on the Mac build, with the numbers.
- [ ] Put to the owner as a choice in the inbox, with how to try it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:03Z started
- 2026-12-17T22:11Z Built (uncommitted, branch kit/t087): KIT_REACT_BUILD=production loads React's production build in dev mode (dev-worker preloads react, the reconciler and scheduler with NODE_ENV=production, then sets it back, so our packages keep source positions);
  - health.react says which build Node loaded;
  - a save in that mode re-runs the saved module and its importers and the canvas loads its entries again (the shown entry remounts; entry chosen, knobs and stage kept);
  - an entry that throws shows the component stack React hands the boundary. open-mac/open take --react production. kit-canvas dev passes args after -- to the backend, so the Mac can run it off screen.
  - Build machine: the new conformance group react-production passes (3 checks: build loaded, component save 57 ms and entry save 61 ms to the tree with stage kept, error components listed).
  - A save of Button.tsx under packages/components remounts 21 modules in 0.14 s, same as Fast Refresh (0.13 s).
- 2026-12-17T22:21Z Pushed kit/t087 (on top of kit/t075-load), run 50171691619.
  - Mac off screen (tests/bench/react_build_mac.sh, 3 runs): first visits dev -> prod median ms BigListScreen 55.6 -> 16.6, BigListTemplateScreen 44.8 -> 21.6, BarInsets 30.3 -> 15.5, Compare 25.4 -> 13.5, BounceLists 24.3 -> 18.4, Bar 21.7 -> 19.7.
  - Reloading a failed entry on the development build not done (one React build per process: a thread restart under a live window); the stage shows React's component stack instead.
  - Seen on the build machine, not from this change: canvas-control.health.assistive read true once in three runs (and health.recovers once), with the session off: something turns the window's accessibility on mid-run there;
  - passes on the runners.
- 2026-12-17T22:42Z Run 50171691619 (kit/t087) passed, all ten jobs; conformance 194 PASS on both (react-production group, health.react).
  - First visits on the runners, ms, dev -> prod, arm64: BigListScreen 49.5 -> 34.1, BigListTemplateScreen 44.7 -> 39.8, BarInsets 27.1 -> 19.0, Bar 26.3 -> 25.5, BounceLists 23.4 -> 18.2, Compare 23.0 -> 16.3;
  - x86_64: 58.3 -> 43.4, 68.6 -> 68.5, 35.6 -> 24.9, 44.3 -> 28.5, 29.7 -> 22.3, 27.6 -> 19.8. React render ms falls 2 to 3x (Bar 11.5 -> 3.9).
  - Conformance job +30 s (519 vs 491 s arm64). Reported to the coordinator; finished from my side.
- 2026-12-17T22:44Z coordinator: the agent's run 50171691619 green on all ten jobs.
  - First visits, development to production build of React, off screen on the Mac (median of 3): the 10,000-row React list 55.6 to 16.6 ms, the template list 44.8 to 21.6, toolbar insets 30.3 to 15.5, compare 25.4 to 13.5;
  - over all 29 entries the median goes 10.0 to 7.6 ms and the worst 74.9 to 31.7.
  - Not built: reloading a failed entry on the development build (React's build is fixed per process); an entry that throws shows the component stack with our positions instead.
  - Stacked into kit/land22 with the other reviewed branches for one run on the combined tree.
- 2026-12-17T22:50Z done

## Result

Not taken, by the owner's decision (D82, 2026-12-17): "we'll simply use the dev build when developing, and the prod build when making prod releases of our apps."

The switch was built and measured (run 50171691619 green; first visits off screen on the Mac: the largest React list 55.6 to 16.6 ms, toolbar insets 30.3 to 15.5, the median of all 29 entries 10.0 to 7.6);

it stays on branch kit/t087 and is not landed.

Timings are judged on the production bundle.
