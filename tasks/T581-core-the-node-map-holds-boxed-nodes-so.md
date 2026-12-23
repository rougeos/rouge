---
id: T581
title: Core: the node map holds boxed nodes, so that its growth is small
status: in-progress
owner: t389-perf
area: kit
created: 2026-12-22
updated: 2026-12-23T19:09Z
---

## Goal

The core keeps every node in a map whose slots hold the node itself, 3,464 bytes each. When the map doubles, an app's memory jumps by 13.9 to 27.7 MB at once.

With the map holding a pointer to each node, a doubling costs 8 bytes a slot. The patch is two lines and the template's insert, written during T541 and never built.

It waits on a measurement, the coordinator's condition: conformance timings and the canvas's switching, before and after, at 2 and 4 CPUs, since every node access gains an indirection.

## Done when

- [ ] Conformance timings and canvas switching measured before and after at 2 and 4 CPUs, with the figures in the log
- [ ] If no slower beyond noise: landed, with the memory at a map's doubling measured before and after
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
