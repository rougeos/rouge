---
id: T384
title: Framework: a missing or broken app bundle fails the start loudly instead of leaving a blank window
status: in-progress
owner: framework agent
area: kit
created: 2026-12-22
updated: 2026-12-22T03:26Z
---

## Goal

An app started on a bundle that does not exist opens a window, draws nothing, prints no error and never exits.

Found on 2026-12-22 by the renderer update's agent (T042): a check of its own named a bundle that its job does not build, and on the workflow's runners the window stayed blank for 90 seconds with every thread asleep. On the build machine an old copy of the bundle happened to be there, so the check passed. Two full runs and about an hour went into looking for a fault in the renderer.

A bundle that cannot be read, or that fails while loading, must end the start with a clear error and a failing exit code, in the development command and in a packaged app alike.

## Done when

- [ ] The cause named: where the start path swallows a missing or unreadable bundle, and whether a bundle that throws while loading is swallowed the same way
- [ ] A start on a missing bundle, an unreadable one and one that throws at load ends within a second with an error naming the path and a failing exit code; a behaviour check for each, seen to fail first
- [ ] Checked by the coordinator and on main

## Log

- 2026-12-22T03:11Z started
- 2026-12-22T03:20Z The cause, read in packages/cli/node/launch.mjs.
  - In the worker model (the default), the bundle was the worker's own file. Its load error goes to the launcher's thread as a worker 'error' event, but that thread is held in the drawing loop (host.run) and runs no JavaScript. So the error was never printed, the window opened blank, and nothing closed it.
  - The same holds for an unreadable bundle (a folder, no permission) and for one that throws at load. A bundle that throws after the renderer connected ends the worker, and the window is drawn busy for good.
  - On the interface thread, a throw at load printed one line and closed the window, but exited 0.
  - In dev mode, a missing entry or one that throws is caught by the dev worker's handler for uncaught errors: it is logged as app-error and the window stays blank.
  - Check written first: packages/cli/test/start_failures.py, a new behaviour part start-failures in shard 3.
  - Seen to fail on the remote machine, without the fix (branch kit/t384-missing-bundle at f5e171a1):
  - missing, missing through --app, a folder, a file with no read permission, throws, throws after render, dev missing and dev throws all hung (stopped after 20 s);
  - throws-interface exited 0;
  - a bundle that loads starts (pass).
- 2026-12-22T03:26Z First fix run (70f23f91): the unreadable cases now pass, but the four throw cases ended in a few hundredths of a second with status 0.
  - Found: at the renderer's new pin, closing a window ends the process itself with status 0 (its fast exit). Nothing after the drawing loop runs, so the launcher's exit code after host.run is never reached.
  - So a failed start now writes its line and ends the process with status 1 through a new native function, exitNow (_exit, as the shell's no-surface exit does). It is called from the thread that loaded the app; in the worker model the worker loads the bundle through app-worker.mjs.
  - Pushed as e6330134; checking on the remote machine.
