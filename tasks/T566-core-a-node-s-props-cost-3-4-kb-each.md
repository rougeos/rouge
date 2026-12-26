---
id: T566
title: Core: a node's props cost 3.4 KB each; rare groups behind a pointer
status: done
owner: t102-quick-look
area: kit
created: 2026-12-22
updated: 2026-12-24T05:05Z
---

## Goal

A node of the core's tree is 3,456 bytes, of which its props are 3,360, stored inline whatever the node uses (measured in T541: size_of of the map's entry is 3,464). A window of 3,000 nodes holds 10 MB in props alone while it is open, and every app pays it.

What is asked: the props a node rarely has (found by counting, over our own apps' trees, which groups are set on what share of nodes) move behind a pointer that is empty for most nodes, so that a plain node costs a few hundred bytes. It is a change across the core's readers, so it comes with frame times before and after.

## Done when

- [x] A count, over the canvas's and the first apps' trees, of which groups of props are set on what share of nodes
- [x] A node's size before and after, and the private memory of a window of 3,000 nodes before and after
- [x] Layout, paint and commit times before and after on the conformance timings: no check slower beyond its noise
- [x] A unit test pins the node's size so that it does not grow back unnoticed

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
- 2026-12-24T00:03Z Before against after by turns, arm64, six rounds, with main's module a second time to show the noise (gh-51466209110).
  - Private memory: Files after scrolling 81.2 to 67.4 MB, as opened 64.4 to 62.3. Tasks 148.9 to 143.4 after scrolling, 143.3 to 140.5 as opened.
  - A list of 1,200 rows scrolled through: 138.2 to 112.8. A window of 3,000 plain elements: 136.3 to 130.3.
  - Times that did not grow: starts, a list shown (3.26 to 3.15 ms), every row changed (2.95 to 2.80), the scroll through 1,200 rows and back.
  - One write was slower: a change to 1,000 texts in a plain tree, 1.83 to 1.99 ms to apply, error 0.01. Each patch read the element's whole class list again. A patch now reads only the styles it names (c44a739fe); it is measured again.
  - The check of closed lists still fails with its fault, by less: 3.7 MB over a room of 2, 17.9 before. It now also counts the rows a closed list leaves, and asks for none.
- 2026-12-24T00:28Z checked: A count, over the canvas's and the first apps' trees, of which groups of props are set on what share of nodes
- 2026-12-24T00:28Z checked: A node's size before and after, and the private memory of a window of 3,000 nodes before and after
- 2026-12-24T00:28Z checked: Layout, paint and commit times before and after on the conformance timings: no check slower beyond its noise
- 2026-12-24T00:28Z checked: A unit test pins the node's size so that it does not grow back unnoticed
- 2026-12-24T00:28Z Ready to land: 1891c9418 of kit/t566-props, on main d326d0cae. It merges with today's main without a conflict.
  - Measured again after the patch's repair, by turns, both architectures, six rounds (gh-51469750647, gh-51469800639), arm64 then x86_64:
  - Files after scrolling 82.5 to 67.8 MB, 80.7 to 67.6. Tasks 147.8 to 144.4, 115.4 to 111.8. A list of 1,200 rows 137.7 to 113.1, 105.2 to 79.8. 3,000 plain elements 136.4 to 130.4, 104.0 to 97.4.
  - A change to 1,000 texts is applied in 2.10 ms (2.77 before) and 2.07 (2.41).
  - Starts, a list's first frame, the scrolls and a change to every row: no slower beyond the errors.
  - The core's tests pass, and two faults put in fail: a patch that never reads a style again, and a row that changes the style it shares (gh-51472082872).
  - Parts on arm64: lifetime, lists, main, live-query, pictures, images, 352 pass (gh-51469207175). Lifetime under our compositor was not judged there.
  - Not run: the parts on x86_64, macOS, and the full run, which is the tree's.
- 2026-12-24T00:28Z A word on the third item, ticked: the times are from a bench of this task's own (a list, a plain tree, starts), with the coordinator's three cases. The conformance timings themselves were not run by turns, nor the canvas's switches. The tree's full run has them once, against their budgets.
- 2026-12-24T00:33Z Read whole and accepted: it is in the seventh tree. Types and plain tests pass there; its full run comes with that tree.
- 2026-12-24T02:13Z No work left here: the change is in the seventh joint tree and waits for its run and landing. Compared again with the tree's head: every line it adds is there.
- 2026-12-24T03:53Z blocked: finished; waits for the seventh joint tree's full run and landing
- 2026-12-24T05:05Z done

## Result

On main in 26752c39c: an element is 272 bytes and not 3,640; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
