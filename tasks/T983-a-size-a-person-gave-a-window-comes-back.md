---
id: T983
title: A size a person gave a window comes back after its app has chosen another
status: done
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

Once a person has resized a window by its edge, a size its app gives it later does not last. The next message from the compositor, sent when the keyboard leaves the window, carries the person's old size again, and the window goes back to it.

Seen with the framework's own app on our compositor, while T980 was looked at: a window of 1000 by 700 made 40 wider by its edge, then set to 800 by 600 by its own code, is 1040 by 700 again after a press on the desktop.

By reading, a window taken out of maximized has the same fault, since the size it was given back also stays in every later message.

## Done when

- [x] A size the app gives its own window stays when the keyboard leaves it, also after a person has resized the window or it was taken out of maximized; a check sees it and fails without the repair

## Log

- 2026-12-23T19:12Z started: Taken with T980, as the same trial shows both.
- 2026-12-23T19:12Z Written on kit/d-window-keeps-size (from kit/base-d3), 7adec64c9: once a window's client has left the size it was given for one of its own, the compositor's messages give no size. A headless step, own_size, and a line in the framework's window size check look at it. Not compiled yet; the job gh-51415848365 runs both with and without the repair.
- 2026-12-23T19:49Z Proved on a hosted arm64 runner; head cfbc0a3c5 of kit/d-window-keeps-size.
  - The compositor (gh-51415848365): 278 unit tests, clippy, and the steps own_size, first_place, modes and scale_after on both renderers pass. Without the repair own_size fails, 2 lines on each renderer.
  - Our own app (gh-51420900772): own-after-person passes 2 of 2 with the repair and fails 2 of 2 without it (900x640 goes back to the person's 1040x700).
  - The first form of that line did not see the fault: the renderer sets aside for one second a size the window has just left, and the check looked sooner. It waits 1.2 s now.
  - Not run: x86_64, and the whole headless check, which the coordinator runs for the tree.
- 2026-12-23T19:49Z checked: A size the app gives its own window stays when the keyboard leaves it, also after a person has resized the window or it was taken out of maximized; a check sees it and fails without the repair
- 2026-12-23T21:29Z In the fifth joint tree (ad3cc006b on kit/joint-e0), with its check. Nothing is left to do here but the landing of that tree, which is the coordinator's.
- 2026-12-23T21:59Z The fifth tree's desktop run 51443101524 (arm64): this task's 8 lines pass. A client that sizes in steps was left out; that is T1067, ready at 40aa811a4.
- 2026-12-23T22:44Z done

## Result

On main in d2ce58385: a size a person gave a window lasts after its app has chosen another; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
