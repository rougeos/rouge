---
id: T432
title: Framework: what runs when an app's last window closes
status: in-progress
owner: localization agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:58Z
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
- 2026-12-22T05:58Z Linux today, measured on the remote machine under sway, with a probe app: a 20 ms tick written to a file, process exit and beforeExit handlers, and SIGTERM, SIGINT and SIGHUP listeners.
  - Worker model (the default), last window closed (swaymsg kill): the process ends 13 ms after the close, status 0. The worker's last tick is 4 ms before the close. Nothing of the app runs after it: no exit handler, and no 'closed' event (the renderer's fast exit skips the backend's step after the loop).
  - Worker model, SIGTERM: killed by the signal in 4 ms, status -15. Nothing runs: a worker's signal listener is never called (Node delivers signals to the main thread only), and the main thread is held in the drawing loop.
  - Interface-thread model, last window closed: status 0 in 7 ms, nothing runs.
  - Interface-thread model, SIGTERM: the app's own SIGTERM listener runs at once (that thread pumps Node's loop), then its exit handler; status 0 in 9 ms.
  - What the renderer offers (rune-host quit/):
  - App::on_quit_cleanup(timeout, hook): on an interactive quit, closing the last window included, the hook gets a token, and the loop waits until it is finished or the timeout passes, then fast-exits.
  - exit_deadline and fast_exit(last) also exist.
  - It does not handle SIGTERM in a release build (only a dev build's state handoff does).
  - macOS: being measured on the macOS test VM.
