---
id: T384
title: Framework: a missing or broken app bundle fails the start loudly instead of leaving a blank window
status: done
owner: framework agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:39Z
---

## Goal

An app started on a bundle that does not exist opens a window, draws nothing, prints no error and never exits.

Found on 2026-12-22 by the renderer update's agent (T042): a check of its own named a bundle that its job does not build, and on the workflow's runners the window stayed blank for 90 seconds with every thread asleep. On the build machine an old copy of the bundle happened to be there, so the check passed. Two full runs and about an hour went into looking for a fault in the renderer.

A bundle that cannot be read, or that fails while loading, must end the start with a clear error and a failing exit code, in the development command and in a packaged app alike.

## Done when

- [x] The cause named: where the start path swallows a missing or unreadable bundle, and whether a bundle that throws while loading is swallowed the same way
- [x] A start on a missing bundle, an unreadable one and one that throws at load ends within a second with an error naming the path and a failing exit code; a behaviour check for each, seen to fail first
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
- 2026-12-22T03:31Z With the fix (e6330134), on the remote machine, behaviour parts start-failures, template and main: 155 PASS, no FAIL.
  - missing, missing through --app, a folder and a file with no read permission: status 1 within 0.02 s, with no window opened. The line says 'kit-react start: cannot read the app's bundle PATH: it does not exist' (or 'it is a folder', 'no permission to read it').
  - Throws at load (worker, interface thread, after the renderer loaded and rendered) and dev throws: status 1 within 0.01 s of the line 'kit-react start|dev: the app's bundle|entry PATH failed to load: <stack>'.
  - dev missing: status 1 at once, before any window.
  - A bundle that loads still starts and runs.
  - Pushed e39c0244 with a real run (the Rust change adds the macOS job).
- 2026-12-22T03:31Z checked: The cause named: where the start path swallows a missing or unreadable bundle, and whether a bundle that throws while loading is swallowed the same way
- 2026-12-22T03:31Z checked: A start on a missing bundle, an unreadable one and one that throws at load ends within a second with an error naming the path and a failing exit code; a behaviour check for each, seen to fail first
- 2026-12-22T03:53Z Run 50963822763 on kit/t384-missing-bundle head e39c0244 passed on arm64: build, unit and pictures, conformance, behaviour 1 to 3 and the shard check, plus the macOS compile, added because Rust changed. x86_64 was not run.
  - In behaviour-3, all ten start-failures checks PASS: each failure exits 1 within 0.1 s of the start (0.59 s for dev-throws), and within 0.02 s of its line.
  - Ready for the coordinator to land.
- 2026-12-22T03:54Z Read by the coordinator; run 50963822763 read green; not landed.
  - Fault found in the reading: the image's launcher is one bundled file (os/elements/kit/launcher.bst), and the fix starts the app's worker from a second file beside the launcher, which does not exist there. On the image every app in the default thread model would fail to start. Kit's checks run the launcher from the source tree and cannot see it.
  - Sent back: the launcher must still work as one lone file, and kit's own CI gains a check that builds the launcher as the image does and starts an app with it.
  - The branch also conflicts with main in the behaviour parts' two files; to be merged.
- 2026-12-22T04:13Z The coordinator found a fault before landing: the image's launcher is one file that esbuild bundles from cli.mjs (os/elements/kit/launcher.bst). The worker model named app-worker.mjs beside it, and on the image no such file exists, so no built app would have started.
  - A check that catches it, added to start-failures: the launcher bundled with the element's esbuild options into an empty folder, the native module and the fonts named as the image's /usr/bin/kit-react names them. A built app must draw its first frame through it in the default model (lone.starts), and a bundle that throws must fail loudly through it (lone.throws).
  - Seen to fail on the remote machine against the app-worker.mjs form (ae967c90): lone.starts drew no first frame and lone.throws hung for 20 s.
  - The fix (e79bf2b2): the worker is started from a few lines of text (Node's eval, APP_WORKER in launch.mjs) that import the bundle, so it needs no file. app-worker.mjs is gone. With it, all 12 start-failures checks pass on the remote machine, lone.starts and lone.throws included.
  - Merged main into the branch (64a03429): both sides' parts kept, pseudo-entries and start-failures in shard 3, and the shard check passes (46 parts in 3 shards).
  - The start time of each form is being measured on the remote machine.
- 2026-12-22T04:19Z Start time of each form, 20 starts each of the components' test app on the remote machine, median time from spawn to first frame:
  - main's form (the worker's file is the bundle): 50.5 ms from the source tree, 48 ms from the lone file;
  - this branch (the worker from text): 50.5 ms and 49 ms.
  - From launch() to the first frame, all four are 35 ms. So the change costs nothing measurable.
  - The coordinator's suggested form (the worker's file is the launcher itself) would add the parse of the 22.8 KB lone launcher in the worker, 0.4 ms. It was not taken anyway: the launcher's entry is not always cli.mjs (the canvas starts through @rouge-kit/cli/launch), and the worker would run the command line's top level a second time behind a guard in every entry. The text needs neither.
  - What ran after host.run on main, and no longer runs now that closing the window ends the process with status 0 (the renderer's fast exit; seen on the remote machine: a line after host.run is never printed, and no exit handler of the main thread runs):
  - the launcher's process.exit(0): harmless.
  - In the backend (crates/backend-rune/src/lib.rs, run_loop): busy::closing() and emit(Event::Closed).
  - So the app's worker never gets its 'closed' event (packages/react/src/reconciler.ts: windowClosed, then process.exit(0)), and no worker exit handler runs.
  - Among those is the canvas control server's exit hook (packages/canvas/node/control/server.mjs), which removes the session record and its socket and logs control-closed. Records whose process is gone are cleaned when sessions are next listed (session.mjs checks that the pid is alive), but the socket file stays.
  - No app state is saved on close anywhere in kit or apps/ (searched for exit, beforeExit, closed and SIGTERM handlers). So nothing is lost, but the canvas's cleanup and the Closed event are dead. That is for the coordinator to make a task of if wanted.
  - Pushed 0798f275 and started a run with the macOS job (kit/tests/tools/ci macos).
- 2026-12-22T04:36Z Run 50971001294 on kit/t384-missing-bundle head 0798f275 passed on arm64 (build, unit and pictures, conformance, behaviour 1 to 3, the shard check) and on the macOS compile. x86_64 was not run.
  - All 12 start-failures checks PASS in behaviour-3, lone.starts and lone.throws included. main's pseudo-entries part passes beside it.
  - Ready for the coordinator to land.
- 2026-12-22T04:39Z Landed on main (36ccbae7), read by the coordinator on run 50971001294 (arm64 and the macOS compile green; x86_64 follows on main's run).
  - The first form would have broken every app on the image: the image's launcher is one bundled file, and the fix named a second file beside it. Sent back; the check came first (the launcher built exactly as the image's element builds it, into an empty folder, then an app started through it) and was seen to fail on that form.
  - The form that landed: the worker starts from a few lines of text inside the launcher; no second file, nothing changed under the base system's folder. Start time unchanged (50.5 ms from the source tree, 49 ms from the one file, median of 20).
  - Known and accepted: closing a window now ends the process at once, so code after the drawing loop no longer runs (nothing saves state there today). The canvas control server's socket file is left behind on close; a follow-up task.
- 2026-12-22T04:39Z checked: The cause named: where the start path swallows a missing or unreadable bundle, and whether a bundle that throws while loading is swallowed the same way
- 2026-12-22T04:39Z done

## Result

A start that cannot load its app's bundle (missing, unreadable, or throwing while it loads) ends within a second with one line naming the path and status 1, from the source tree and from the image's one-file launcher. On main at 36ccbae7. What runs when a window closes is followed in T432.
