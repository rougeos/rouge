---
id: T985
title: Compositor: several screens, connected and taken away while in use
status: in-progress
owner: t985-screens
area: kit
created: 2026-12-23
updated: 2026-12-25T22:43Z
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
- 2026-12-23T20:24Z The design has a new section, what it leaves room for so that several desktops (T629) can follow; from T629's reading of the source. Head 47df6f420, document only, one commit on top of the one in the fifth tree; the coordinator is asked to accept it.
  - One thing in the page was wrong and is corrected: a window's place to return to is counted from its screen's corner, not in the plane, since a screen can come back elsewhere.
- 2026-12-23T20:33Z Step 1 is begun ahead of its hour, at the coordinator's word: first the files that none of the four open compositor branches touches. Branch kit/t985-per-screen, from the fifth tree; three commits, 9cd04cd93, none meant to change anything that can be seen.
  - What keeps the screen on is looked for on every screen there is.
  - A pass's screen is read once, where the pass is prepared, and handed to the frames and the grips' tints.
  - A popup that goes remembers the screen that showed it.
  - This is a small part. The four branches share 17 of the source files; the state of a screen, and the functions nearly every caller uses, are in those. So the rest waits until the four are in. Nothing is checked yet: the hosted run is started.
- 2026-12-23T20:41Z The coordinator agreed to one line in main.rs, so the design's two questions have their names now (screens.rs): every window there is, and the windows in sight on a screen. Five places ask the second. With one screen both answer the same.
  - The design page has four more pieces of state that belong to one screen, found on the way. One of them would show: a frame of one screen marks a window's new corners as shown on the other too, where the old ones would stay.
  - Head 54bf603a9 of kit/t985-per-screen; its hosted run is gh-51433397660, not ended yet.
- 2026-12-23T20:47Z The first three commits (9cd04cd93), gh-51431949062, arm64: 279 unit tests, clippy, and 12 steps in both renderers, 1140 PASS and 0 FAIL.
  - The run itself is marked failed, by my job script and not by the compositor: it counted the lines that say a step begins as well as those that say it ended (49, where it expected 24). All 24 steps ended with 0 failed.
  - The run of the head 54bf603a9 (gh-51433397660) has the same wrong count and will be marked failed for it too; it is judged by its lines.
- 2026-12-23T20:56Z The part of step 1 that could be done now is done: kit/t985-per-screen, 54bf603a9, five commits; it stays off the tree until the step is whole.
  - Its run gh-51433397660, arm64: 279 unit tests, clippy, 12 steps in both renderers, 1140 PASS and 0 FAIL, all 24 steps ended with 0 failed. It is marked failed for the wrong count of my job script told above, which is repaired.
  - Not run: the whole headless check, x86_64, bench_frames. They come with the whole step.
  - The rest waits for the coordinator's word, when the four open compositor branches are in.
- 2026-12-23T22:17Z blocked: The rest of step 1 waits for four branches to be in the tree (T664, T972 with T455, T1007, T1008), then for the coordinator's word. What could be done before is ready: 54bf603a9 on kit/t985-per-screen.
- 2026-12-23T22:44Z The page is on main in 75ed6b00e.
- 2026-12-23T23:33Z OS coordinator: whether a laptop goes on with its lid closed and a monitor connected is the owner's to say, since D135 allows no exception today. The recommendation is yes, as on macOS, with sleep within 5 seconds once the monitor is unplugged. It is asked when the steps for several screens begin.
- 2026-12-25T22:42Z Moved forward: the owner wants 120 pictures a second with a 5K screen attached (T1566), and today the desktop draws only one screen.
  - The rest of step 1 no longer waits for T1007 and T1008, which wait for an answer of the owner's. They will be brought onto the new tree when they are answered.
  - Of the four branches it waited for, T664 and T972 with T455 are on main.
- 2026-12-25T22:42Z unblocked
- 2026-12-25T22:43Z assigned: t985-screens
- 2026-12-25T22:43Z started
- 2026-12-25T22:43Z t985-screens takes step 1: branch kit/t985-step-1 from main 2662b1b91. Reading and counting first; a plan goes to the coordinator before code.
