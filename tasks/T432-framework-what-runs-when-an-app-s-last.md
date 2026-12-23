---
id: T432
title: Framework: what runs when an app's last window closes
status: done
owner: localization agent
area: kit
created: 2026-12-22
updated: 2026-12-22T08:18Z
---

## Goal

Since T384, an app whose last window closes ends its process at once, with status 0, from the renderer's own fast exit. Code after the drawing loop no longer runs.

Nothing saves state there today, so nothing is lost. But:
- the backend's closing step and its Closed event are skipped, so the app's worker never hears that the window closed, and no exit handler of the worker runs;
- the canvas control server's exit hook is among them: its socket file is left behind (its session record is cleaned later, since the reader checks that the process is alive).

With apps keeping their working state in the database (D501), an app must have one sure moment to finish a pending write when its last window closes. That moment has to exist and be documented before an app relies on it.

## Done when

- [ ] It is decided and written in the framework's docs what an app may rely on when its last window closes (a last event with a bound on its time, or nothing and writes are always made as they happen), agreed with the apps' coordinator.
- [x] The canvas control server leaves no socket file behind when its window closes; a check holds it.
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
- 2026-12-22T06:06Z macOS today, measured on the macOS test VM with the same probe (the close button pressed for real, the window without its title bar):
  - Worker model, close button: the process ends 203 ms after the press, status 0. The worker ticks until about 70 ms before the end. No exit handler and no 'closed' event run.
  - Worker model, SIGTERM: killed in 9 ms, status -15; nothing runs.
  - Interface-thread model: the close is the same as the worker's (212 ms, nothing runs). On SIGTERM the app's listener and exit handler run, status 0.
  - The renderer's own devtools 'quit' request did not end the process within 10 s, in either model; that is a side note, not a path an app uses.
  - So on both platforms, in the default model, an app gets no moment at all at exit today.
- 2026-12-22T06:13Z Proposal sent to the kit and apps coordinators. In short:
  - An app relies on nothing at exit: it writes as the user works.
  - The framework still gives one last event, onClosing(reason), bounded at 200 ms. It comes on a closed last window, on an app quit and on SIGTERM, with the reason closed, quit or ended (D501 needs the difference).
  - SIGTERM is caught by the framework in every thread model.
  - The canvas control server's clean-up runs in the same event.
  - Waiting on both coordinators' answers; the apps coordinator was asked what its apps hold between writes.
- 2026-12-22T06:13Z The agent measured what an app gets today when it ends, and proposed the rule; the coordinator agreed to it.
  - Today an app gets nothing: after its last window closes the process ends in 13 ms on Linux and 203 ms on macOS with no event; on a request to end (the session ending, an update) it is killed in 4 to 9 ms.
  - The rule: an app relies on nothing at exit and writes as the user works. The framework still gives one last event, bounded at 200 ms, the same on a closed last window, an app quit and a request to end, with the reason (closed, quit, ended). The window is hidden at once.
  - Added by the coordinator: an interrupt and a hang-up go the same way; the handler can be removed; the doc says which exits give no event (a crash, a kill, a power cut, a failed start).
  - The apps' coordinator is asked what its apps hold in memory between writes; the bound is argued again if anything holds longer than 100 ms.
- 2026-12-22T06:14Z The kit coordinator agreed to the five points; build. Its additions:
  - SIGINT and SIGHUP go the same way as SIGTERM (reason ended).
  - onClosing returns a function that removes the handler. Several handlers may be registered; the wait ends when all have settled or at the bound. A handler that throws is logged in one line.
  - The event is the process's, not a window's.
  - The start failure of T384 keeps no event; the doc says which exits give the event and which do not.
  - The reason is a closed set of three strings.
  - The rule goes in app-structure.md with a controller template; first, in bold: an app correct only with the event is not correct.
  - The macOS quit paths are checked where the test VM can show them.
- 2026-12-22T06:22Z Built on kit/t432-last-window (86bbaef1, [skip ci]): onClosing in @rouge-kit/react, bounded at 200 ms.
  - The backend takes the renderer's quit-cleanup step: the event goes to the app, and the process ends at the app's answer or at the bound.
  - SIGTERM, SIGINT and SIGHUP are caught once each and become a quit with the reason ended; a second signal ends the process at once.
  - The canvas control server removes its socket and record in the same event.
  - Remote run on the branch, under sway: every check passes.
  - closed: write on disk, 42 ms, status 0.
  - ended, by SIGTERM, SIGINT and SIGHUP: 37 to 74 ms, status 0.
  - A handler that never settles, and one that never returns: ended at 236 and 239 ms, with the log line.
  - A second SIGTERM: status -15 in 54 ms.
  - canvas-control close.socket-gone: socket and record gone, 24 ms.
  - Next: the same checks with main's backend, seen to fail; the interface-thread model; our compositor; macOS.
- 2026-12-22T06:30Z Seen to fail with main's backend (remote run, the branch's checks over main's crates): 7 of the 8 closing checks fail.
  - Nothing written; SIGTERM, SIGINT and SIGHUP kill the app (-15, -2, -1); no bound.
  - canvas-control close.socket-gone fails: the socket and the record are left behind.
  - Found and fixed: with the app on the drawing thread, a closed window gave no write: Node's loop is run through the window's state, which is gone once it closes.
  - A close the person asks for is now made a quit (the window is hidden for the wait, not destroyed).
  - closing.sway.interface.closed passes since (b7c28201), as does everything else; canvas-control close.socket-gone passes (49 ms).
  - macOS test VM at ae377ab9, with the close button clicked, Command-Q and the three signals (status, ms, reason):
  - worker: close 0/218/closed, Command-Q 0/289/quit, SIGTERM 0/75, SIGINT 0/76, SIGHUP 0/78, all ended.
  - interface: Command-Q 0/120/quit, the signals 0/73 to 79/ended; close gave no write (the fault above; re-checking at b7c28201).
  - Bound on macOS: 389 and 399 ms from the click, of which about 190 ms is macOS's own close, measured before T432 too.
  - Our compositor's half (closing.ours) needs the compositor build, which the remote container cannot do (no libudev): left to the workflow's painter job.
- 2026-12-22T06:37Z Two faults found by the checks and fixed:
  - With the app on the drawing thread, a handler that never returns held the process for good: the bound's thread was started after the event, which runs the handlers in place there. It now starts first, and ends the process 300 ms after the bound if the renderer cannot (closing.sway.bound.interface-hang: 560 ms).
  - The close-as-quit fix (b7c28201) checked on the macOS test VM: every path writes in both models: close 208/241 ms, Command-Q 226/151 ms, the three signals 74 to 79 ms, reason right in each.
  - Remote run at ec94beec: all 11 closing checks and canvas-control pass.
  - Full workflow started on ec94beec with macOS and the painter's job: run 50991951164.
- 2026-12-22T06:43Z macOS test VM at ec94beec, from the click, Command-Q or signal to the end of the process (status, ms, reason):
  - worker: close 0/202/closed, Command-Q 0/205/quit, SIGTERM 0/77, SIGINT 0/82, SIGHUP 0/78, all ended.
  - interface: close 0/208/closed, Command-Q 0/120/quit, the three signals 0/76 to 78/ended.
  - A handler that never settles: 401 ms (worker) and 405 ms (interface); one that never returns: 397 ms (worker) and 914 ms (interface, ended from the bound's thread).
  - Not shown there: a logout, restart or shutdown asked by macOS. The renderer skips its cleanup step on a session end, so such an exit gives no event today.
- 2026-12-22T06:56Z checked: The canvas control server leaves no socket file behind when its window closes; a check holds it.
- 2026-12-22T06:56Z Full run 50991951164 on ec94beec (arm64, with macOS and the painter's job): passed, 11 jobs.
  - behaviour-2: 441 PASS, 0 FAIL, 0 UNJUDGED; all 13 closing checks pass, our compositor's included (closing.ours.closed, 64 ms). The part takes about 2 s.
  - conformance: canvas-control.close.socket-gone passes (63 ms); 250 PASS, 0 FAIL, 0 UNJUDGED; its one KNOWN is T098, not this work.
  - The macOS job compiles the backend with the signal catch.
  - x86_64 was not run: nothing that differs between architectures changed.
  - 9d6d0328 only adds the part's time to kit/docs/ci.md (Markdown, no run). Ready for the coordinator to read and land.
- 2026-12-22T07:04Z The coordinator's three points (#1597), on kit/t432-last-window at 80c55ba0, [skip ci]:
  - The dead end of run_loop is removed (busy::closing and emit(Closed) after app.run, which never returns).
  - closing.rs's close_requested says what must change when an app can have several windows. The doc's table has its line for the macOS session end.
  - A signal that is ignored when the backend starts is left ignored (the old action is read first).
  - Finding on that third point: Node itself sets an inherited ignored signal back to its default as it starts, before any code of ours runs (Node 26, remote machine: SigIgn of a node started with SIGHUP ignored lacks SIGHUP, and a hang-up kills it with status -1).
  - So under Node the guard never fires, and a nohup app is ended by a hang-up. Today it ends gracefully, with the event (status 0, written ended); before T432 it was killed.
  - The new check closing.sway.ignored.SIGHUP prints KNOWN with what happened. It turns into a PASS/FAIL check if a runtime keeps the disposition.
  - Remote run: 13 PASS, 1 KNOWN, 0 FAIL; with main's backend, 10 FAIL.
- 2026-12-22T07:06Z Per the coordinator (#1604): no KNOWN line. closing.sway.ignored.SIGHUP is now a plain check: an app started with the hang-up ignored still ends at a hang-up, with the event and its write (status 0, 40 ms).
  - One row of app-structure.md's table says why: the runtime resets the inherited ignore before our code runs.
  - The guard stays in the code.
  - Remote run at d6117a2f: 14 PASS, 0 FAIL; canvas-control passes. Waiting for the coordinator's word to merge main (T244 stage 2 lands first).
- 2026-12-22T07:13Z Plan from the coordinator (#1607): at 'T432: merge', merge origin/main and origin/kit/t433-burst-check as it then stands (both change reconciler.ts), push with [x86_64], send the run. T433 lands first, then T432 on that run. Waiting on it.
- 2026-12-22T07:39Z Merged for landing, as planned (#1607, #1620):
  - origin/main a23c79a5 (T244 stage 2): conflicts in node-host's lib.rs, platform.ts, behaviour.sh, the shards file and changes.md, each resolved by keeping both sides (closing goes in shard 2 beside main's new shell-feed in shard 3).
  - T433's merged head 82e6710c: reconciler.ts merged cleanly (T433 changes notifyOnNextCommit, T432 the closing event; no overlap). changes.md: both entries kept, T432's first.
  - Pushed 31259511 with [x86_64]; the macOS job comes with the Rust change, and our compositor is built in every run since T437.
- 2026-12-22T08:14Z Run for landing: 51002185868 on 31259511 (main a23c79a5 and T433's 82e6710c merged), all 17 jobs green on arm64, x86_64 and macOS.
  - arm64 behaviour-2: all 14 closing checks pass, our compositor's included; 442 PASS, 0 FAIL, 0 UNJUDGED.
  - x86_64 behaviour-2: the 12 sway checks pass; closing.ours is UNJUDGED as documented (x86_64 never gets the compositor).
  - canvas-control.close.socket-gone passes on both (63 and 44 ms).
  - Sent to the coordinator for landing.
- 2026-12-22T08:17Z done
- 2026-12-22T08:18Z Landed by the coordinator as 4cb50a0c, on run 51002185868. Clean-up done:
  - ~/rouge-test/t432 (15 GB) removed from the macOS test VM, and checked gone.
  - My rex session t432 there is ended.

## Result

On main as 4cb50a0c (2026-12-22), from kit/t432-last-window 31259511 on run 51002185868: all jobs green on arm64, x86_64 and macOS. The decision is recorded as D219 (379e1122).

Read by the coordinator in behaviour-2: on arm64, 14 closing lines PASS, under sway and under our compositor (closed in 65 ms; the three signals; the 200 ms bound with a handler that never returns, 216 ms; the interface thread hanging, ended by 500 ms; a second signal ends at once). On x86_64, the 12 lines under sway PASS; the two under our compositor are UNJUDGED there as documented (that architecture never gets the compositor in a framework run).

Not covered: macOS at the session's end (T445). The apps coordinator has the entry in kit/docs/changes.md and was told.
