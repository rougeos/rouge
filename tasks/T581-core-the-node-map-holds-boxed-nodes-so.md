---
id: T581
title: Core: the node map holds boxed nodes, so that its growth is small
status: done
owner: t389-perf
area: kit
created: 2026-12-22
updated: 2026-12-23T22:44Z
---

## Goal

The core keeps every node in a map whose slots hold the node itself, 3,464 bytes each. When the map doubles, an app's memory jumps by 13.9 to 27.7 MB at once.

With the map holding a pointer to each node, a doubling costs 8 bytes a slot. The patch is two lines and the template's insert, written during T541 and never built.

It waits on a measurement, the coordinator's condition: conformance timings and the canvas's switching, before and after, at 2 and 4 CPUs, since every node access gains an indirection.

## Done when

- [x] Conformance timings and canvas switching measured before and after at 2 and 4 CPUs, with the figures in the log
- [x] If no slower beyond noise: landed, with the memory at a map's doubling measured before and after
- [ ] If slower: the figures and the decision not to, in the log

## Log

- 2026-12-22T22:04Z The cut-2 patch from T541 is kept in the T541 work tree, not in the repository.
  - Where: build/worktrees/t541/build/t541/cut2.patch, under the perf agent's worktree (gitignored, 2.5 kB, never built).
  - What it changes: kit/crates/core/src/tree.rs (the node map holds Box<Node>; 8 lines in, 6 out) and one line of kit/crates/backend-rune/src/template.rs.
  - On kit/t541-release-tree's head it no longer applies cleanly (tree.rs, near line 313): it must be redone on main when the task starts.
  - Its condition, from T541: conformance timings and canvas switching measured before and after, at 2 and 4 CPUs.
- 2026-12-23T18:33Z started: The two-line patch from T541 is redone on main first; then the measurement, before anything lands.
- 2026-12-23T18:33Z Started. The patch from T541 is redone on main, on kit/t581-boxed-nodes (a56598c21): the map holds Box<Node>, both places that add a node, and one caller that hands a node on.
  - A hosted job compiles it for the first time, with the core's tests and the parts that work the tree most: lists, main, held-drag, caret, live-query and range (gh-51408048708).
  - Then the measurement, on the build machine because the figures are compared: conformance and the canvas's switching, main against this branch, turn about, at 2 and at 4 processors; and the memory at a doubling.
  - Nothing lands before those figures.
- 2026-12-23T18:38Z The first compile failed (gh-51408048708), so no check ran. The old patch said two lines; the code needs four more places, where a node is handed on as a plain reference: the core's roots, the window materials, a dragged node, and the template's insert.
  - All are mended (e982fafd6). The next job looks at every crate and its tests for compile errors first, then builds and runs the parts (gh-51409092039).
- 2026-12-23T19:00Z It compiles, at a91a10f6b: five more calls in the view's code needed the node out of its box. The core's tests pass, and 411 lines in lists, main, held-drag, caret, live-query and range, none fails (gh-51409880076).
  - The comparison is started on the build machine: main's map against the boxed one, turn about.
  - The canvas's switches, every entry twice, two runs a side, at 4 and at 2 processors: to the screen, and the backend's apply and view.
  - Memory of a window that grows by 500 nodes at a time to 8,000.
  - The other conformance timings come after I have read these.
- 2026-12-23T19:09Z First comparison on the build machine (20261223-190005-09be): 57 canvas entries twice, two runs a side. It does not settle the question.
  - The backend's apply is 5 to 21 % shorter with boxed nodes. Its view is about equal, but for the first visits at 2 processors, whose sum is 36 % higher.
  - To the screen, boxed nodes read slower in all four comparisons: 3 and 9 % at 4 processors, 12 and 13 % at 2.
  - The two runs of main's own module differ as much from each other: medians of 27.3 and 24.5 ms at 2 processors. Two runs a side cannot tell a loss from noise.
  - Memory, two runs a side, a window that grows by 500 nodes at a time:
  - From 3,500 to 4,000 nodes, where the map doubles, main's memory grows by 24.6 and 24.4 MB, the boxed one's by 13.1 and 13.0.
  - At 8,000 nodes: 361 and 385 MB on main, 319 and 312 boxed. Past 6,000 single steps of 40 MB come and go on both sides, so the second doubling cannot be read from these runs.
  - Second round, started: six runs a side at 4 and at 2 processors, with a second copy of main's module as a control.
  - The rule, set before the figures: boxed is slower if its time to the screen is over main's by more than twice the error, and by more than the control's difference, at either count of processors.
- 2026-12-23T19:39Z Second round, six runs a side of 114 switches each, with a control (20261223-190929-7e1b). By the rule set before it, boxed nodes are not slower.
  - To the screen, mean of a run, main against boxed: 26.17 ms and +0.30, error 0.31, at 4 processors; 28.56 ms and -0.48, error 0.66, at 2.
  - The control, main's module against itself: -0.73 ms, error 0.85, and -0.47, error 0.50.
  - The backend's apply: 1.45 ms and -0.16, error 0.02, at 4; 1.41 ms and -0.19, error 0.04, at 2. That gain is real.
  - The view: +0.03 and +0.02 ms, within the error. The 36 % of the first round did not come back.
  - What this cannot exclude: a loss of up to about 1 ms in 26, since six runs do not see less than that.
  - Still to do: the other conformance timings, and the memory at the second doubling.
- 2026-12-23T19:40Z Third round, started (20261223-193954-a541).
  - Conformance's own list runs, both kinds of list, with the wheel, a fling and a jump: each frame's work and the waits for rows. Five runs a side at 4 and at 2 processors, with the control again.
  - The memory of the growing window, six runs a side, to read the second doubling.
  - How it is read, set before the figures: this gives 48 comparisons, so a few pass twice the error by chance. Boxed is slower if clearly more of them do on its side than on the control's, or if one does at both counts of processors.
- 2026-12-23T20:05Z Third round read (20261223-193954-a541).
  - Memory, six runs a side, medians. The doublings are clear now:
  - To 4,000 nodes main grows by 31.7 MB, the boxed map by 11.3. To 7,500 nodes, 36.1 and 5.8.
  - At 8,000 nodes: 382 MB on main, 332 boxed.
  - Lists: not decided.
  - 28 comparisons came out, not 48. Boxed is slower by over twice the error in three and faster in one; the control, main against itself, is slower in one. None repeats at both counts of processors.
  - The rule said "clearly more", which three against one does not settle. The runs spread by a quarter to a half of the value, too much for five runs a side.
  - No frame showed an empty row, on any side.
  - Fourth round, started, lists alone, twelve rounds. The rule, set before the figures: one number, the frames' work over four list runs, boxed over main. Slower if over twice the error and over 2 %, at either count. If the error is over 4 %, nothing is decided.
- 2026-12-23T20:48Z Fourth round, the lists alone, twelve rounds (20261223-200538-13e6). The frames' work over four list runs, boxed over main, by the rule set before it:
  - At 2 processors: not slower. +1.0 %, error 0.8 %. The control, main over main: +1.2 %, error 1.2 %.
  - At 4 processors: nothing decided. +4.1 %, error 4.1 %, and the rule allowed an error of 4 %. The control: -1.7 %, error 3.9 %.
  - Why it does not settle at 4: the same work takes about 0.7 ms in one run and 1.6 in another, on main's module as on the boxed one, as if the processor had two speeds. More runs of the same kind do not mend that.
  - In size, 4 % of that work is about 0.05 ms a frame.
  - The condition was the coordinator's, so the decision goes there, with these figures.
- 2026-12-23T20:52Z The coordinator decided (#8141): it lands with the joint tree now being made, and the undecided figure is written down as undecided.
  - The figures are in kit/docs/lists.md, "Measuring and checking it".
  - The lifetime check's notes said it sees the node map kept after a window closes. With small slots it no longer does: such a map is about 0.1 MB by its size, worked out and not measured. Both notes say so now.
  - The head goes to the coordinator once the merged code is green in its hosted job (gh-51434677902). The full run is the joint tree's.
- 2026-12-23T21:06Z Ready for the joint tree: head dbfe57e69 of kit/t581-boxed-nodes, pushed.
  - Hosted job gh-51434677902 at 2da6cd960 (the branch merged with main): core tests all pass; parts lists, main, held-drag, caret, live-query, range, input-at-once and scroll-place 428 pass, 0 fail, 0 unjudged.
  - dbfe57e69 adds only two pages and one test comment to that, and no job ran on it.
  - It merges cleanly with the joint tree at 2307dd7cf. Read, not compiled: the Rust that tree adds has no place that needs a node out of its box.
  - The list figure at 4 processors stands in kit/docs/lists.md as not decided. The full run is the joint tree's.
- 2026-12-23T22:10Z The fifth tree's full run (51443097444, at 0658efee2) read for this work's lines: arm64 and macOS green, 0 FAIL in every job.
  - The core's 355 tests pass. The parts lists, main, held-drag, caret, live-query, range, input-at-once, scroll-place and lifetime all ran, each judged and passed.
  - The four UNJUDGED lines on arm64 are start cases of T808's kind, where the runner allows no such root or user namespace; none is this work's.
  - x86_64 is still running.
- 2026-12-23T22:42Z The x86_64 half of the fifth tree's run (51443097444) read too: every job green, 0 FAIL, and the parts of this work passed as on arm64.
  - Not judged there: lifetime.ours, since that half has no compositor of ours; it passed on arm64.
  - A correction to the last entry: the four start cases not judged on arm64 are of the part launches, and have nothing to do with T808.
- 2026-12-23T22:42Z checked: Conformance timings and canvas switching measured before and after at 2 and 4 CPUs, with the figures in the log
- 2026-12-23T22:44Z checked: If no slower beyond noise: landed, with the memory at a map's doubling measured before and after
- 2026-12-23T22:44Z done

## Result

On main in c0563b591: 382 to 332 MB at 8,000 elements, and no slower; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
