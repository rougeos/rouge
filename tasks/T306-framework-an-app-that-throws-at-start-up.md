---
id: T306
title: Framework: an app that throws at start-up shows a blank window and says nothing
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-21
updated: 2026-12-23T20:09Z
---

## Goal

Found on the first image's play set (T299, 2026-12-21): an app whose start-up throws shows a blank window and logs nothing.

The case: the demo app opened its database in its read-only install folder; an await at the top of its bundle rejected; the window stayed open and empty, and neither the app's output nor the journal had a line.

An app that fails to start must say so: one line on its error output with the error, a non-zero exit, and no window left open (or a window that says the app could not start, if one is already shown). The same for an error thrown while the first frame renders.

## Done when

- [x] A check: a bundle that throws at start-up exits non-zero with one line naming the error, and leaves no window; seen failing first
- [x] The same for an error in the first render
- [x] Landed on main on a run the coordinator has read

## Log

- 2026-12-23T18:43Z assigned: t298-bar-pictures
- 2026-12-23T18:44Z started: First what later work already changed: T384 ends a start whose bundle fails while loading, with one line and status 1. Two cases have no check yet: a rejected await at the top of the bundle, and an error in the first render. By reading, the second is only logged by a built app, and since T590 no window ever shows. To be seen failing before any change.
- 2026-12-23T18:50Z The change is written and pushed (250ab0255 on kit/t376-names-and-starts); a hosted job builds it and runs the check.
  - A built app with no window on screen now ends with status 1 and one line when: its first render or first effect throws; something it awaits before its first render fails; it runs without a window and fails there, or its window goes with the failed tree.
  - An error once a window is on screen is only logged, as before. A piece of the desktop, a program that goes on after errors, and dev mode are unchanged.
  - The check was written first; its run on the code before the change has not ended yet.
- 2026-12-23T18:51Z The check's run on the code before the change (gh-51410469031), read:
  - Fail there, as they must: first-render and first-effect in both thread models (the app was still running 20 s after its error), and first-start in the worker model.
  - Already right before this task: an error or a rejected await while the bundle loads, in both models (T384), and first-start with the app's code on the interface thread.
  - later-render failed there by a fault of the check, not of the app: it looked for the first frame in the last 600 characters of the log only. Repaired; its result counts from the next run.
- 2026-12-23T19:04Z First job on the change (gh-51411476899, 250ab0255, arm64), read:
  - Ends now, within 0.01 s of its error, three runs of three: a first render or a first effect that throws, in both thread models; an app without a window; a kept app whose window goes with its failed tree.
  - Still hung: first-start in the worker model. The thread ends before the app's first render, and until then nothing watches it: neither the renderer's report nor the native module's.
  - Repaired in 0fc2ae6ab: the launcher's own lines in the worker end the process then, with the thread's status and its error. The same for an app that calls process.exit before it renders, which in a worker ended the worker alone.
  - Two cases added: first-exit, and first-wait (a timer throws while the window is still held).
  - lifetime.sway.line.sandboxed failed in this job: it built the module without the checks' hooks, which that check needs. The next job (gh-51414274184) builds with them, so it will show.
- 2026-12-23T19:18Z The whole change is right on Linux arm64 (gh-51414274184, 0fc2ae6ab; the head since then, 4d9154bcf, adds only the part's time in a table).
  - start-failures: 26 checks, three rounds, all pass. An app that fails before it shows anything ends within 0.01 s of its error, in both thread models. One that fails with its window on screen goes on: still there 4.9 s after its error.
  - Beside it: lifetime 58, launches 191, first-content 40, closing 12, shell 21, no failure. lifetime.sway.line.sandboxed passes with the checks' hooks built in, so its failure in the job before was the job's.
  - Not run by me: macOS, x86_64, and what needs our own compositor.
- 2026-12-23T19:18Z checked: A check: a bundle that throws at start-up exits non-zero with one line naming the error, and leaves no window; seen failing first
- 2026-12-23T19:18Z checked: The same for an error in the first render
- 2026-12-23T20:09Z checked: Landed on main on a run the coordinator has read
- 2026-12-23T20:09Z done

## Result

On main in ae45e0aeb: an app that fails before anything is on the screen ends, with one line that names the error; kit run 51420238207 and desktop run 51420244117, read job by job (Linux arm64 and macOS).
