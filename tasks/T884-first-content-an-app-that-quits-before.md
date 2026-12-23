---
id: T884
title: First content: an app that quits before its window was ready never shows it
status: in-progress
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T15:22Z
---

## Goal

An app that is told to quit before its first content was drawn ends without its window being seen.

Found on 2026-12-23 while the first-content check was mended (T766): on busy processors, such an app showed its window for an instant as it ended. Seen once there, and never in the 360 results of hosted runs at hand.

The owner's rule is that no window opens blank (D230); a window that flashes as its app ends breaks it too.

## Done when

- [ ] The order of the quit and of the first content is found in the code, with the case that shows the window
- [ ] Such a window is never mapped, shown by a check that fails without the change, repeated on processors held busy

## Log

- 2026-12-23T15:20Z started
- 2026-12-23T15:21Z The order that shows the window is found by reading, and a change with its check is pushed: kit/t884-quit-unseen, c. 20 lines of the framework and one new check, on top of kit/first-content-slow-start. Not run yet.
  - The order: the end is asked for while the app's thread is busy. When it is free, the app renders its first content, and that lets the held window go. Only then does the app answer that it has closed. The window shows for the time in between.
  - So it is not only a matter of busy processors: an app that takes some time to close should show it every time. The new check does that on purpose: an app that takes 150 ms to close.
  - The change: once the app's end was asked for, nothing lets a held window go.
  - Waiting for the build machine, after T857: the check with and without the change, idle and with the processors held busy.
- 2026-12-23T15:22Z Hosted run 51367633031 started on bd306a75f, on the coordinator's word: arm64 and macOS. It is the first compile, and runs the check with the change. The case without the change goes with the next job on the build machine.
