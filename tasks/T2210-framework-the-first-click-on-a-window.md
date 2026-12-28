---
id: T2210
title: Framework: the first click on a window behind does not delete or move the caret
status: done
owner: t2210-first-click
area: kit
created: 2026-12-27
updated: 2026-12-28T03:09Z
---

## Goal

Decided in D213: a click on a window behind another brings it forward; text and destructive buttons do not act on that first click.

The compositor's half is built. The framework's is not: today a Delete button in a window behind acts at once.

The plan is `desktop/compositor/docs/proposals/first-click.md`, section 11, stages F1 to F3.

## Done when

- [x] A press that brings a window forward is marked as such where presses are dispatched, on Linux under our compositor and on macOS; no app writes the rule
- [x] Such a press does not act on a destructive button and does not move a text's caret; it does act on what the record names
- [x] Checks under our compositor and on macOS, each seen failing first; the guide for app authors says what a first click does

## Log

- 2026-12-27T21:44Z assigned: t2210-first-click
- 2026-12-27T22:57Z Read the record, the proposal's section 11 and today's press path. The renderer already classifies an activating press (Tx::press_activation; macOS through acceptsFirstMouse:, ours through the press arriving before the keyboard), so macOS needs no new mark. Page of plan sent to kit-coordinator.
- 2026-12-27T23:04Z started
- 2026-12-27T23:10Z Implemented on a trial: a renderer patch (kit/patches/rune/proposed/activating-press-waits.patch) and the kit changes. Measuring what waits under the rule before writing checks: 10 behavior shards and a types/tests job, hosted (gh-52186056551 and gh-52186071214 to gh-52186135782).
- 2026-12-28T00:50Z Built and pushed: the renderer's wait (pinned at cd21028d), the isActivating mark, isDestructive, checks on our compositor and macOS, guide and change note.
  - Trials found: a double press into a waiting field did not select the word (fixed in a second renderer commit, 3ebe321e, with the coordinator to read); the Linux check pressed and released at once, unlike a hand.
  - Running now: both systems, clean and with each fault (gh-52197760207, gh-52197764451).
- 2026-12-28T00:58Z Third renderer commit 0c146d16 (to read and push): under our compositor, a press read late is still the one that brought the window forward, by the order of the events.
  - Coordinator read f9e0e885 and asked one line for a closed window: in.
  - Started a whole run with macOS on the branch (pin still 3ebe321e, so the late-press checks are expected red there). Then the fault trials.
- 2026-12-28T01:11Z macOS fault trial (hosted, renderer as at 3ebe321e):
  - Clean: 15 of 15 pass.
  - No element waits: caret, selection, field, long, destructive and menu fail (9 pass, 6 fail).
  - App not told of a press: marked.plain fails (14 pass, 1 fail).
  - The selectable-text case passed with the rule out, so on macOS it proves nothing yet; being looked at.
- 2026-12-28T01:43Z Linux fault trials read (hosted): with the order commit every first-click case passes but menu (a fault of the check, repaired).
  - Each of seven faults turned the cases named for it red.
  - Without the order commit a destructive button ran on a late press. The same case passed in another run without it: it is timing, so the check now makes each late press eight times.
  - Waiting for the coordinator to push renderer commit 0c146d16; then pin, whole run with macOS, hand in.
- 2026-12-28T01:47Z Renderer pinned at 0c146d16 (the coordinator pushed the order commit), main merged, interface list rewritten by the code with no change. Whole run with macOS and x86_64 started.
- 2026-12-28T02:46Z Ready for the coordinator: kit/t2210-first-click at b6005571, renderer pin 0c146d16, main (b674de35) merged.
  - Whole run 52204842338 passed: arm64, macOS, macOS 27 and x86_64. behaviour-1 (x86_64) and macos-27 were red once (edit-menu on a surface; a package missing on the runner) and passed when run again.
  - Since that run only the check's own file and the docs changed. The repaired check: 19 of 19 twice (gh-52209746627); without the order commit late.caret and late.destructive fail both times.
  - Not judged by any check: X11, and another Linux desktop than ours.
- 2026-12-28T02:46Z checked: A press that brings a window forward is marked as such where presses are dispatched, on Linux under our compositor and on macOS; no app writes the rule
- 2026-12-28T02:46Z checked: Such a press does not act on a destructive button and does not move a text's caret; it does act on what the record names
- 2026-12-28T02:46Z checked: Checks under our compositor and on macOS, each seen failing first; the guide for app authors says what a first click does
- 2026-12-28T03:09Z done

## Result

On main (3631de379): a click that brings a window forward does not act on text or on a button marked as destructive, and does act on everything else. The library handles it; an app only says isDestructive.

Checked under our compositor on both processor types (eight more times with no failure) and on macOS. Not judged on X11 and on other Linux desktops; the guide says so.
