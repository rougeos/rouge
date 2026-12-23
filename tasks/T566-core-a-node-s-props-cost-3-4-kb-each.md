---
id: T566
title: Core: a node's props cost 3.4 KB each; rare groups behind a pointer
status: in-progress
owner: t102-quick-look
area: kit
created: 2026-12-22
updated: 2026-12-23T23:45Z
---

## Goal

A node of the core's tree is 3,456 bytes, of which its props are 3,360, stored inline whatever the node uses (measured in T541: size_of of the map's entry is 3,464). A window of 3,000 nodes holds 10 MB in props alone while it is open, and every app pays it.

What is asked: the props a node rarely has (found by counting, over our own apps' trees, which groups are set on what share of nodes) move behind a pointer that is empty for most nodes, so that a plain node costs a few hundred bytes. It is a change across the core's readers, so it comes with frame times before and after.

## Done when

- [ ] A count, over the canvas's and the first apps' trees, of which groups of props are set on what share of nodes
- [ ] A node's size before and after, and the private memory of a window of 3,000 nodes before and after
- [ ] Layout, paint and commit times before and after on the conformance timings: no check slower beyond its noise
- [ ] A unit test pins the node's size so that it does not grow back unnoticed

## Log

- 2026-12-23T23:01Z assigned: t102-quick-look
- 2026-12-23T23:01Z started
- 2026-12-23T23:04Z Begun with the count, before any change (kit/t566-count, a trial that never lands).
  - What T581 gave is not counted again: it boxed the node, so that the map's growth is small. A node's own size stayed as it was, about 3.4 KB.
  - Read in the code: a template list keeps up to 1,200 rows built, and each of a row's nodes holds a whole copy of its props, both styles included. So a list that was scrolled may hold more nodes than the window's own tree. The count takes both.
  - The count runs over Tasks, Files, Messages and 40 of the canvas's entries: which props and styles are set, how many styles are equal, and what copies of each weigh in the C library (gh-51459575895).
- 2026-12-23T23:10Z The count (gh-51459575895, arm64; 41 of the canvas's entries). A node is 3,640 bytes on main now, its props 3,544.
  - Where they go: the two styles take 1,224 each, 69 %. Everything else is 1,096.
  - Nodes: Files 521 as opened and 4,327 after scrolling a few screens and back; Tasks 1,117 and 1,705; Messages 523 and 2,326; a canvas entry about 1,070 and 220 in lists.
  - Most are rows of template lists, which keep up to 1,200 rows built: in Files 4,278 of the 4,327.
  - Set on what share of nodes, Tasks' tree, Files' rows, canvas's tree: classes 94, 100, 99 %; inline style 3, 55, 13; text 50, 18, 42; id 23, 9, 38; label 4, 0, 35; an icon's drawing 0.4, 9, 2.
  - Every other prop with room of its own is on 0.4 % of nodes or fewer, but for a row's named actions (9 % in Files).
  - Few styles differ: Files' 4,277 class lists are 17 different ones, Tasks' tree has 76 among 704.
  - Weight of the props held in line: Files 14.4 MB scrolled, Tasks 5.8, Messages 7.9.
  - Also seen, not in this task's goal: the props kept as sent (raw) weigh 1.8 MB in Tasks' tree and about 4 MB in a canvas entry, half of it class lists.
- 2026-12-23T23:12Z The coordinator agreed to the three moves (#8550). Written on kit/t566-props, not compiled yet (gh-51460900201 compiles it and runs the core's tests and six parts).
  - Both styles and an icon's drawing are shared pointers, so a list's rows point to their template's. A row that differs copies the style then, and has the template's again when it no longer does; a test holds that no other row shows the change.
  - The rare props are one pointer, empty for most elements. Reading them is written as before, so no reader changed.
  - Next: frame times by turns (a list's first frame, a scroll through 1,200 rows, a commit that changes every row), and private memory of Files and Tasks, on both architectures.
- 2026-12-23T23:45Z It compiles, and nothing it touches broke (arm64).
  - gh-51460900201: lists, main, held-drag, live-query, range and scroll-place, 281 pass, none fails.
  - gh-51465261014: the core's tests all pass, the size of an element at most 272 bytes among them (3,640 before), and the list of what an installed app's bundle relies on is unchanged.
  - Under way: before against after by turns on both architectures (gh-51466209110, gh-51466234874).
  - Also under way: the memory check of closed lists, with its fault put back (gh-51466388944). Its bound rests on what a kept row weighed, and rows now weigh far less, so it may no longer see one.
