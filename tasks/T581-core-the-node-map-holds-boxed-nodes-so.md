---
id: T581
title: Core: the node map holds boxed nodes, so that its growth is small
status: in-progress
owner: t389-perf
area: kit
created: 2026-12-22
updated: 2026-12-23T18:38Z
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
