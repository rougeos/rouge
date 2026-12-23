---
id: T985
title: Compositor: several screens, connected and taken away while in use
status: in-progress
owner: t310-lock
area: kit
created: 2026-12-23
updated: 2026-12-23T19:49Z
---

## Goal

Our compositor draws one screen. A person who plugs a monitor into a laptop gets nothing on it, and T121 (monitors do not flash), T122 (layouts remembered for each monitor) and the menu bar's place all assume that several screens work.

This task is that base: a second screen that appears, shows windows and goes away again, each at its own scale and refresh rate. No task for it was found when the board was read (T982).

The owner, 2026-12-18 (D171): "For multi-monitor support, it should be as much as possible like macOS, where the connected monitors don't flash when plugging in a new one."

## Done when

- [x] A short design accepted by the coordinator: where a new screen goes, which one has the menu bar and the dock, a window over two screens at two scales, what happens to windows when a screen goes and comes back, frames and refresh for each screen, the lock screen on all of them, what an app is told
- [ ] Built in steps that can each land, with checks on headless screens that come and go; nothing on the first screen blinks or waits for the second
- [ ] Seen on real hardware with two screens (the lab machine or the laptop, by its coordinator)

## Log

- 2026-12-23T19:13Z started: Reading for the design while T980's proving job runs; the design comes first, nothing is built.
- 2026-12-23T19:18Z The design is written: desktop/compositor/docs/proposals/several-screens.md on kit/d-several-screens. Nothing is built.
  - Counted: 167 reads of the one output in 95 functions of 19 files, and 19 pieces of state kept once that belong to one screen.
  - Read in the library at our pin: switching a screen on is a call that waits, on the thread that draws every screen; and when the card is short of bandwidth, a running screen whose scene is not handed over is drawn black. Both have a proposed way around, to be tried before step 3 is built.
  - Six steps; the first changes nothing that can be seen. Three questions for the owner, each with a pick. They are not in the inbox: the coordinator reads the page first.
- 2026-12-23T19:21Z The coordinator has accepted the design. Added to the page, head 2c42deb2a of kit/d-several-screens: what happens when the call that lights a screen never comes back, the scale of a screenshot over two screens, and that the three questions are held.
  - Step 1 waits for tree E and an hour the coordinator gives; nothing of it is written until then. Next, after T980 and T983: the trials of section 5 on a virtual card, if the hosted runner's kernel has one.
- 2026-12-23T19:21Z checked: A short design accepted by the coordinator: where a new screen goes, which one has the menu bar and the dock, a window over two screens at two scales, what happens to windows when a screen goes and comes back, frames and refresh for each screen, the lock screen on all of them, what an app is told
- 2026-12-23T19:49Z The trial of section 5 on a virtual card is run (gh-51422680541; the hosted runner's kernel has one). Two screens at 60 Hz, the second switched on and off five times each way: the first missed no refresh.
  - All on one thread: the call holds us 1.2 to 1.3 ms. Lit by a thread first: 17.9 to 18 ms, one refresh of the new screen, since the library's last call waits for it. So that call must be made not to wait, in step 3.
  - It says nothing of a real monitor, which a virtual card does not have. That waits for the test machine; the same program can be used (branch kit/t985-virtual-card, not for landing). The page has the numbers.
  - A first run (gh-51421924015) drew nothing, by a fault of the program, and counts for nothing.
