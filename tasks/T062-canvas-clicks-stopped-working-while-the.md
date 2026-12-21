---
id: T062
title: Canvas: clicks stopped working while the window stayed up
status: done
owner: reliability agent
area: kit
created: 2026-12-17
updated: 2026-12-17T06:15Z
---

## Goal

The owner (2026-12-16, evening): "In the canvas app, I can't click on sidebar items anymore." "I can't click on anything actually."

The canvas on the owner's Mac had been open about 95 minutes, on main, in dev mode with the app's JavaScript on a worker.

The process was alive at 0% CPU, its log had no error, the renderer's inspect socket still answered (title and a picture), but the canvas's control socket files (live-*.json and .sock) had disappeared from its run folder and no thread of the app's worker showed in a sample of the process.

The last log lines were hot updates for two test files (one reported 22 minutes from save to frame, one 15 seconds). A restart fixed it.

Find the cause, make it reproducible, fix it, and make the failure visible if the app's side ever stops again (a log line, and the window's busy state rather than a window that silently ignores input).

The coordinator's evidence is in the gitignored build/kit-mac/incidents/ (the log and a two-second thread sample).

## Done when

- [x] The cause, stated with evidence; a check that reproduces it and fails before the fix.
- [x] If the app's worker stops or stops answering, the log says so and the window shows it.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T05:08Z started
- 2026-12-17T05:12Z Evidence read. The app's worker had exited: no worker thread in the sample, and the control record and socket are removed by the worker's own process 'exit' handler (control/server.mjs).
  - The main thread is held inside host.run, so the launcher's worker.on('error') can never run: any worker death is silent.
  - The switch recorder (build/kit-mac/switches.jsonl) shows the last working click at 18:32:49 local, two switches between Files entries, 5 min after the only stylesheet hot update of the session (design/theme.css, 18:27).
  - Suspect: Stage.tsx's fixture database closed twice (Fast Refresh re-runs the effect cleanup, closing the live db; the next switch closes it again in a timer, node:sqlite throws, uncaught in the worker).
  - Reproducing next.
- 2026-12-17T05:12Z rouge-de-web has no Rust toolchain; using rouge-de-ts instead, in a folder of my own (~/t062).
- 2026-12-17T05:21Z Fix written (Stage.tsx closes a fixture database once and only when nothing shows it; dev mode logs uncaught errors instead of ending the worker; the worker's end is logged from its own thread; node-host's cleanup hook on the worker's environment tells the backend, which logs it and draws the window busy for good; a ping/pong draws the window busy when events wait for a stuck worker; only saves that can update the app are timed as hot updates).
  - New check apps/canvas/test/worker.sh. Before-run on the unfixed copy is queued behind the shared lock (all three slots held by other agents' suites since 21:20).
- 2026-12-17T05:27Z Reproduced in the build machine (rouge-de-ts, headless):
  - the canvas in dev mode, a hot update of apps/canvas/src/Stage.tsx while an entry with a fixture database is shown, then switches:
  - the worker dies, the control record and socket vanish, the log holds nothing, presses change nothing, the window draws on.
  - New check apps/canvas/test/worker.sh: 5 of 10 fail on the unfixed tree, 10 of 10 pass with the fix.
  - Running typecheck, npm test, the core protocol test, the components behaviour suite and the busy and canvas-control conformance groups.
- 2026-12-17T05:44Z checked: The cause, stated with evidence; a check that reproduces it and fails before the fix.
- 2026-12-17T05:44Z Commit 75b59fe on branch kit/t062-canvas-worker (not pushed). Cause confirmed: with the old Stage.tsx and the new logging, the log shows 'database is not open' thrown from Stage.tsx's close timer.
  - Checks in rouge-de-ts: worker.sh 10/10 (Node 26), 5 fail on the unfixed tree; typecheck clean; npm test all pass except components style-rules 'start and end' (Window.tsx from main, not this change);
  - kit-core protocol 6/6; components behaviour suite 0 failures (248 PASS, 3 KNOWN as on main);
  - conformance busy and canvas-control all pass. Not verified on macOS.
  - Ready for the coordinator.
- 2026-12-17T05:44Z checked: If the app's worker stops or stops answering, the log says so and the window shows it.
- 2026-12-17T05:45Z coordinator: read the agent's commit 75b59fe (cause: a fixture database closed twice from a timer after a hot update of the canvas's stage, which ended the app's thread silently).
  - Stacked on the sidebar batch as replayed onto main; my check is running (build, unit tests, worker.sh three times, both behaviour suites, restart, switches, conformance).
  - Not yet tried on the Mac: the worker-ended hook, the ping, and the busy layer after a sleep.
- 2026-12-17T06:15Z checked: Checked by the coordinator and on main.
- 2026-12-17T06:15Z done

## Result

On main since 2026-12-17 (c52d592), in the canvas on the Mac after a rebuild (118 entries, no errors in its log).

Checked by the coordinator on Linux on the landed tree:
- npm ci, addon, type check, cargo tests, npm test, the lock file unchanged, components behaviour 409 PASS and 3 FAIL (the template list's glide cases found the list not gliding, T071), tasks behaviour 90 PASS, every picture, restart, switches;
- conformance still running at the time of writing.

apps/canvas/test/worker.sh passes (11 PASS, four runs in two trees).

Not tried on the Mac: the hook that reports the app's thread ending, the ping, and the busy layer after a sleep.
