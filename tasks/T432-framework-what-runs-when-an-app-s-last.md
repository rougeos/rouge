---
id: T432
title: Framework: what runs when an app's last window closes
status: in-progress
owner: localization agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:48Z
---

## Goal

Since T384, an app whose last window closes ends its process at once, with status 0, from the renderer's own fast exit. Code after the drawing loop no longer runs.

Nothing saves state there today, so nothing is lost. But:
- the backend's closing step and its Closed event are skipped, so the app's worker never hears that the window closed, and no exit handler of the worker runs;
- the canvas control server's exit hook is among them: its socket file is left behind (its session record is cleaned later, since the reader checks that the process is alive).

With apps keeping their working state in the database (D501), an app must have one sure moment to finish a pending write when its last window closes. That moment has to exist and be documented before an app relies on it.

## Done when

- [ ] It is decided and written in the framework's docs what an app may rely on when its last window closes (a last event with a bound on its time, or nothing and writes are always made as they happen), agreed with the apps' coordinator.
- [ ] The canvas control server leaves no socket file behind when its window closes; a check holds it.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T05:48Z assigned: localization agent
- 2026-12-22T05:48Z started
