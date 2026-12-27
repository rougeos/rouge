---
id: T1578
title: Framework: an app's drawing and JavaScript threads run at once when they wake
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T07:13Z
parent: T1566
---

## Goal

The desktop's own drawing thread asks the kernel for a short time slice, so that it runs at once when it wakes on a busy computer (T1577). An app needs the same for the two threads that make its frame: the one that draws, and the one that runs its JavaScript.

The OS coordinator has tried the call from inside the sandbox: it is let through, and the kernel takes it. It needs no permission from us.

The app's slice is 0.5 ms and the desktop's is 0.3 ms. The kernel lets a woken thread cut in only on one with a longer slice, so the desktop still goes before an app.

A slice is not a larger share: a thread gets as much of the processor as before, in shorter turns.

Not in this task: the request for a fast core, which the desktop makes as well. What it costs when many apps ask is still being read.

## Done when

- [x] On Linux an app's drawing thread and its JavaScript thread each ask once, at their start, for a time slice of 0.5 ms, through one function in `kit-core`; an app written in Rust gets it for its drawing thread too
- [x] A check reads the slices of a running app from the kernel: the two threads have it, no other thread of the app and no program it starts does, and the nice value is as it was; red with each fault
- [x] A kernel that refuses the call, or has no slice to set, changes nothing for the app: no line on its output and no error
- [x] It is on main, and the OS coordinator has the commit

## Log

- 2026-12-26T02:35Z Branch kit/t1578-app-turns. Plan sent to the coordinator: one function in kit-core, called by the drawing loop and the JavaScript thread; the check goes into the launcher-pools part.
- 2026-12-26T02:36Z Commit d91291448 on kit/t1578-app-turns: ask_for_short_turns() in kit-core, called by the drawing loop and the JavaScript thread; five check lines in the launcher-pools part.
  - Trial started as hosted job gh-51884897656: one clean run and five faults.
- 2026-12-26T02:48Z Hosted job gh-51884897656 passed (kernel 7.0, arm64): clean 11 PASS; each of five faults turned exactly its expected lines red.
  - No drawing call: turns-drawing. No JavaScript call: turns-javascript. No reset-on-fork: turns-threads and turns-program. Keep-params: turns-drawing and turns-javascript. Nice +1: turns-nice.
  - Node's own V8 and inspector threads and the JavaScript worker start before the calls. Kit's and the renderer's threads start after the drawing thread's call and are kept off the slice by reset-on-fork. No libuv pool thread existed at the reading.
  - Not run: the full kit run, x86_64, macOS compile, the UNJUDGED path, a refusing kernel.
  - threads.md and turns.rs speak of the compositor's 0.3 ms, which is on main only once T1577 is.
- 2026-12-26T02:48Z checked: On Linux an app's drawing thread and its JavaScript thread each ask once, at their start, for a time slice of 0.5 ms, through one function in `kit-core`; an app written in Rust gets it for its drawing thread too
- 2026-12-26T02:48Z checked: A check reads the slices of a running app from the kernel: the two threads have it, no other thread of the app and no program it starts does, and the nice value is as it was; red with each fault
- 2026-12-26T02:48Z Accepted by the coordinator at d91291448, with hosted job gh-51884897656: clean run 11 PASS, five faults each red on its own lines. It goes into the next joint tree, whose kit run judges it. The worktree stays until it is on main.
- 2026-12-26T02:48Z assigned: kit-coordinator
- 2026-12-26T03:20Z started
- 2026-12-26T04:14Z On main in bb4b64acf: an app's drawing thread and its JavaScript thread each ask for turns of 0.5 ms; kit run 51890867453 and desktop run 51890870472, read job by job.
  - Read on both types: the two threads have it, and the app's other threads and a program it starts do not.
  - A kernel that refuses the call is known from the code alone: its answer is not used and nothing is written. No check shows it yet.
- 2026-12-26T04:14Z checked: It is on main, and the OS coordinator has the commit
- 2026-12-26T04:15Z Item 3's missing check (a kernel that refuses short turns): branch kit/t1573-last-checks from origin/main a80fe274f; reading the code.
- 2026-12-26T04:19Z The refusing-kernel check written (e89be1a20 on kit/t1573-last-checks); hosted trial gh-51895828594 runs the part three times and puts two faults back.
- 2026-12-26T04:38Z Item 3's check is seen red with its faults, branch kit/t1573-last-checks (not landed). The code was right. gh-51895828594: three clean runs 12 of 12; a line on refusal and a panic each turn turns-refused red (11 PASS, 1 FAIL).
- 2026-12-26T04:39Z checked: A kernel that refuses the call, or has no slice to set, changes nothing for the app: no line on its output and no error
- 2026-12-26T04:39Z Item 3's check is read and accepted (the same branch): with the call refused, once as not permitted and once as unknown, an app starts, draws, answers a press and prints what it prints without the refusal (gh-51895828594). A line on its output and a panic are each red. The code was right.
- 2026-12-26T07:13Z done

## Result

On main since the twenty-second build (bb4b64acf), and its last check in cb4132507: an app's drawing thread and its JavaScript thread ask the kernel once for turns of 0.5 ms, so that they run soon after they wake on a busy computer; kit run 51909631493 and desktop run 51909634369, read job by job.
- The last check starts an app under a kernel that refuses the call: nothing changes for the app, and nothing is written to its log.
- What it gives on the real machines is read with T1566.
