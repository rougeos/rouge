---
id: T1890
title: Canvas check: the changed Rust example is looked for after a fixed 1.5 seconds
status: done
owner: t1943-canvas-paths
area: kit
created: 2026-12-27
updated: 2026-12-27T10:41Z
---

## Goal

The check raw-example of the canvas saves a Rust example and looks 1.5 seconds later whether the watcher has shown it. On a runner that was 1.8 times slower than usual the update came later, and the job was red: once in 210 saved runs (52032951670, x86_64).

It must wait for the change itself, without asking the canvas for its health meanwhile, because that request brings the change on its own.

## Done when

- [x] The check waits until the changed example is shown, with a limit that a slow runner does not reach, and still goes red when the watcher does not bring the change by itself (seen red with the watcher's update left out).

## Log

- 2026-12-27T08:17Z assigned: t1943-canvas-paths
- 2026-12-27T08:17Z started
- 2026-12-27T08:32Z Ten turns of the control check green on each processor type (73 ok, 0 not ok); with the watcher's update left out, raw-example red after the whole 30 s (gh-52080733528, gh-52080739680).
- 2026-12-27T08:32Z checked: The check waits until the changed example is shown, with a limit that a slow runner does not reach, and still goes red when the watcher does not bring the change by itself (seen red with the watcher's update left out).
- 2026-12-27T08:33Z Read whole, right, and joined for the fortieth: ten turns right on each processor type, and red for the whole 30 s when the watcher's own update is left out.
- 2026-12-27T10:41Z done

## Result

The canvas's check waits until the changed example is shown, and stays red when the change does not arrive by itself. On main in 0f3579fca with the fortieth version, the whole runs green on both processor types and on macOS (kit 52090782158, desktop 52090795296).
