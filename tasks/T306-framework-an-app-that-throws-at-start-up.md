---
id: T306
title: Framework: an app that throws at start-up shows a blank window and says nothing
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-21
updated: 2026-12-23T18:51Z
---

## Goal

Found on the first image's play set (T299, 2026-12-21): an app whose start-up throws shows a blank window and logs nothing.

The case: the demo app opened its database in its read-only install folder; an await at the top of its bundle rejected; the window stayed open and empty, and neither the app's output nor the journal had a line.

An app that fails to start must say so: one line on its error output with the error, a non-zero exit, and no window left open (or a window that says the app could not start, if one is already shown). The same for an error thrown while the first frame renders.

## Done when

- [ ] A check: a bundle that throws at start-up exits non-zero with one line naming the error, and leaves no window; seen failing first
- [ ] The same for an error in the first render
- [ ] Landed on main on a run the coordinator has read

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
