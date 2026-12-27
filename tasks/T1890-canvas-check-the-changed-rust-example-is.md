---
id: T1890
title: Canvas check: the changed Rust example is looked for after a fixed 1.5 seconds
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T01:16Z
---

## Goal

The check raw-example of the canvas saves a Rust example and looks 1.5 seconds later whether the watcher has shown it. On a runner that was 1.8 times slower than usual the update came later, and the job was red: once in 210 saved runs (52032951670, x86_64).

It must wait for the change itself, without asking the canvas for its health meanwhile, because that request brings the change on its own.

## Done when

- [ ] The check waits until the changed example is shown, with a limit that a slow runner does not reach, and still goes red when the watcher does not bring the change by itself (seen red with the watcher's update left out).
