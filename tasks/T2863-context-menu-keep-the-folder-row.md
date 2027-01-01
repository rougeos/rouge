---
id: T2863
title: Context menu — Keep the folder row highlighted when picking an action
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T09:16Z
parent: T2417
---

## Goal

In the Files preview for T2417, keep Documents selected. Right-click Downloads in the list or sidebar and press Remove from Dock. Watch the targeted row during the press and dismissal. The owner sees it lose focus briefly.

Owner in T2417, 2026-12-31 at 04:51 UTC

Yes that's good. Ship it. One detail: clicking on a menu item unfocuses the row for just a few frames. We need to get kit coordinator on the case to get it fixed.

The entry is Apps/Files/Keep a folder in the dock on kit/t2417-keep-dock at 892f6e13f1. A ContextMenu with shouldFill wraps Table or Sidebar. Its single item changes the sample list of pinned folders while leaving the selected row alone. Check which part of the focus or highlight disappears before fixing it in Kit.

## Done when

- [x] Reproduce or rule out an intermediate loss of focus or highlight frame by frame for Table and Sidebar, with a different row selected.
- [x] Keep the intended row and keyboard focus consistent across choosing an item and cancelling. Check the shared control on both processors.

## Log

- 2026-12-31T04:56Z started
- 2026-12-31T05:03Z Reproduced on hosted Linux (run gh-52904836864): one drawn frame with the selection gray at every dismissal (click, Return, Escape), in Table and in an accent Sidebar, then focused again.
  - The default (fill) Sidebar look does not change with focus. Cause: the menu goes before the list has heard it has the keyboard back.
- 2026-12-31T05:08Z Checks added to the row-menu and row-menu-sidebar parts: red without the repair, 16 failures (run gh-52905746018). Repair pushed (1c57f34263): the list keeps its look until it hears the keyboard is back, or a drawn frame shows it went elsewhere. Ten-round runs started on both processors.
- 2026-12-31T05:23Z State for handover. Head 1c57f34263, pushed, nothing uncommitted.
  - Ten-round runs of row-menu, row-menu-sidebar and row-menu-items, both still running at 05:23 UTC with no output readable yet:
  - arm64 gh-52906251102 (also runs yarn test at the end), x86_64 gh-52906297296 (builds the native module first).
  - gh-52906270532 was a mistake with no built modules and was stopped.
  - Proven: before the repair, one drawn frame shows the selection unfocused at item click, Return, Escape and a press outside, in Table and accent Sidebar, whichever row the menu was about (red run gh-52905746018, 16 failures).
  - Not proven: the repair is green (no result yet); the keyboard-elsewhere check (a dialog) passed without the repair and has not been read with it.
  - Not checked: macOS, where the owner saw it for a few frames; menus in popup surfaces; a choice that opens another window.
  - The default fill Sidebar look does not change with focus; there only the outline on the pressed row goes, and it goes for good.
  - No change note: nothing for an app author to do.
  - Next: read both runs with remote wait, then report for landing.
- 2026-12-31T05:58Z assigned: kit-coordinator
- 2026-12-31T05:58Z The repair holds: ten rounds green on arm64 (gh-52906251102), and eight on x86_64 (gh-52906297296) before the job reached its 45 minutes; no frame shows the row unfocused.
  - A Files test broke with it: when the menu closes, the list asks where the keyboard is, and a component's test has no renderer to answer. The framework now answers "nowhere" there, so no app has to change its tests.
  - All packages' tests: gh-52912265638. Two more rounds on the new commit: gh-52912272416 (arm64), gh-52912289325 (x86_64).
- 2026-12-31T05:58Z x86_64's rounds started again as gh-52912323432: the first one had no built module and was stopped.
- 2026-12-31T06:15Z All green on the new commit: every package's tests (gh-52912265638), and two more rounds on arm64 (gh-52912272416) and x86_64 (gh-52912323432). Joined into the 85th build.
  - Not looked at: the Mac, where it was seen first. The part runs there in the build's own checks.
- 2026-12-31T06:15Z Correction to the last entry: the Mac's checks do not have this part, so nothing has shown yet that it is gone there. It is now being tried on a Mac, with and without the repair.
- 2026-12-31T06:15Z assigned: t2863-mac
- 2026-12-31T06:17Z t2863-mac: writing the Mac trial: the system's menu (the Mac's default), ours in the window and ours in a popup window, with and without the repair. First round on a hosted Mac.
- 2026-12-31T07:06Z t2863-mac: first round on a hosted Mac (gh-52920063772, one round, renderer's drawn frames and the window server's pictures agree).
  - In our own menu in the window (KIT_SYSTEM_MENUS=0) one frame after every dismissal is unfocused, the same with and without the repair, in Table and accent Sidebar: the repair does not hold there.
  - The system's menu (the Mac's default) shows no unfocused frame on item, Escape or outside. Now tracing the order of events.
- 2026-12-31T07:15Z t2863-mac: cause found on a hosted Mac (trace, gh-52921173386). As the menu goes, the answer about where the focus is comes from the frame still on screen, about 12 ms before the list hears the focus is back, so the repair let go too early.
  - New repair (bca25b9541): the list keeps its look until the frame without the menu is on screen. First trial green in our menu in the window (gh-52921630437).
  - Now: all three menus, with and without.
- 2026-12-31T07:42Z t2863-mac: the repair that asked for the shown frame did not hold (the window's answer to one window did not come on the hosted Mac). Now: the list waits 100 ms for the focus to come back, then asks where it went (c994a7f569); green on a hosted Mac 15 in the system's menu and ours in the window.
  - Running: the same on macOS 27 (the owner's version), and the Linux parts on both processors.
- 2026-12-31T07:55Z t2863-mac: hosted Macs on 15 (gh-52924124789) and 27 (gh-52925480916) agree, with the renderer's frames and pictures of the screen.
  - System menu (the default): no unfocused frame, with or without any repair.
  - Ours in the window: one unfocused frame at every dismissal without the repair, none with it.
  - Now: ten rounds with the repair.
- 2026-12-31T08:55Z t2863-mac: done on the Mac. Head e51eeb8bc2; the 85th build has the earlier repair, which does not hold on a Mac.
  - The system's menu (what an app gets by default): no unfocused frame in Table or accent Sidebar, with or without a repair, on macOS 15 (gh-52927117384, ten rounds) and 27 (gh-52925480916).
  - Our menu drawn in the window: one unfocused frame at every dismissal, the same with the earlier repair. New repair (the list waits 100 ms, then asks where the keyboard went): none, ten rounds.
  - Linux again, ten rounds or more on each processor, all green (gh-52924531388, gh-52924559222, gh-52924586131, gh-52924609845). Components and Files tests pass (gh-52934002476).
  - A Mac check added (os.mac.row-menu, about 15 s, ten rounds steady, red without the repair; gh-52929588109).
  - Open: which menu the owner's preview drew. By the code it is the system's, where no fault shows.
- 2026-12-31T08:55Z checked: Reproduce or rule out an intermediate loss of focus or highlight frame by frame for Table and Sidebar, with a different row selected.
- 2026-12-31T08:55Z checked: Keep the intended row and keyboard focus consistent across choosing an item and cancelling. Check the shared control on both processors.
- 2026-12-31T08:56Z The repair for the Mac is read by the coordinator and joined to the 85th build. With a menu that we draw ourselves the row flashed for one frame on a Mac, and the first repair did not hold there; the new one does, ten rounds of ten. With the Mac's own menu, which an app gets by default, no flash was seen with or without a repair.
  - When a choice opens a dialog, the row goes gray about 0.1 s later than before.
  - Open: the owner looks again in the Files preview. If it still flashes there, that preview differs from what was tested.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
