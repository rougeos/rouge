---
id: T2169
title: Desktop's checks: a step that ends when a write is still under way
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T19:22Z
---

## Goal

Part 3 of the desktop's checks ended with an error on `main` once (run 52154117251, x86_64), with 683 checks passed and none failed.

The step puts a folder in the place of the compositor's temporary file, so that a write fails. A write was still under way, so the file was there already.

The compositor is right: it takes away a temporary file that was left. The check has to wait for a write under way.

## Done when

- [x] The places in the check that keep a write from succeeding wait for one that is under way, and take away what a kill left
- [x] With writes made slow the old check ends with the error and the new one passes, on both painters

## Log

- 2026-12-27T18:58Z Repaired with one helper for all eight places; a trial with slow writes and one under load runs, old check and new.
- 2026-12-27T19:22Z checked: The places in the check that keep a write from succeeding wait for one that is under way, and take away what a kill left
- 2026-12-27T19:22Z checked: With writes made slow the old check ends with the error and the new one passes, on both painters
- 2026-12-27T19:22Z Trial (gh-52156127933), writes slowed by 80 ms, both painters: the step that keeps windows for a return ended with the error in 3 of 3 runs of the old check and in none of 3 of the new one, with no check failed.
  - A second step fails 11 of its checks a run with writes that slow, with the old check and the new one alike: it expects the file sooner. At the usual speed it passes. Nothing is changed there.
  - Under load, eight at once, both pass 24 of 24: the error is rare. It closes when the forty-fourth version is on main.
