---
id: T1953
title: List — Leave space below a row scrolled into view
status: done
owner: t1953-list-room
area: kit
created: 2026-12-27
updated: 2026-12-31T02:33Z
parent: T644
preview: canvas kit/t1953-list-room: List: a row at the edge
---

## Goal

Show the owner how a standard list scrolls when selecting a row that is partly below the viewport. Try leaving the same space below the revealed row as at the bottom of the list.

Owner, 26 December 2026 in T644

“For the standard list control we use: when selecting an item that's partly out of scroll, and we scroll into view, it shouldn't align the bottom edge with the bottom of the scrollview, but instead add an extra space, probably to match our bottom padding. We can have a dedicated task for that so that I can properly test it in isolation.”

In Files’ Open With sample on kit/t644-open-choice, select a partly visible row in the long list. AppChoiceList uses TemplateList and native.show with the chosen key. Check the standard List and its shared selection code separately.

## Choice

Is 3 pt, the list's own padding, the right room for a row scrolled into view?

1. 3 pt, the list's own padding
2. 8 pt

## Answer

- 2026-12-31T00:53Z wrote: Replied in line.

## Thread

- 2026-12-27T05:42Z agent, iteration 1: Press a row that is half out of view, at the bottom or the top. The list moves so that the whole row is in sight, with a little room to the edge. 3 pt is the list's own padding; at 8 pt the tops of the next row's letters show under it.
  - Before, a click did not move the list at all; only the arrow keys did. The move is instant, as with the keys.
  - your turn: is 3 pt right?
- 2026-12-31T00:53Z owner: For the table, 3 is good. For the Files list, 4 is good. Can we standardize the larger list as a kit component too?
- 2026-12-31T00:53Z agent, state: Read: 3 pt for the table, 4 pt for the Files list, and the larger list becomes a component of the library. Looking at what is there.
- 2026-12-31T00:53Z agent: Thank you. 3 pt in the ordinary list is in the desktop already, and 4 pt is what the larger one has. The larger list becomes a component of the library (T2834); the Open With dialog and the chooser in Files will both use it, looking as they do now.

## Done when

- [x] Offer an isolated preview with enough rows to select a partly visible row by click or keyboard. Let the owner compare the space with the list’s bottom padding.
- [x] After the design is approved, check a middle row, the final row and a fully visible row that should stay put. Tell Apps how the Open With list can use the result.

## Log

- 2026-12-27T05:17Z assigned: t1953-list-room
- 2026-12-27T05:17Z started
- 2026-12-27T05:18Z Read the code on main: a row moved to by keys already stops the list's own padding from the edge (T1628, on main since 2026-12-26).
  - kit/t644-open-choice, where the owner saw it flush, does not have that commit.
  - List and Table do not scroll on a click at all, by the code (not yet seen running).
  - Plan sent to kit-coordinator.
- 2026-12-27T05:29Z kit/t1953-list-room e7ac72c4c: a click on a partly hidden row brings it into view (List, Table).
  - Canvas entry "List: a row at the edge": the list with 0, 3 and 8 pt of padding, and Files' chooser.
  - Hosted trial gh-52062951151 running (types, stills, clicks and arrow keys).
- 2026-12-27T05:35Z kit/t1953-list-room 50e030b5a: the entry is ready for kit-coordinator to look at.
  - Hosted trial gh-52063270027: types ok; 18 PASS, 0 FAIL (click and arrow keys at 0, 3 and 8 pt).
  - Not yet posted as a round.
- 2026-12-27T05:42Z preview: canvas kit/t1953-list-room: List: a row at the edge
- 2026-12-27T05:42Z asked: Is 3 pt, the list's own padding, the right room for a row scrolled into view? (1: 3 pt, the list's own padding; 2: 8 pt)
- 2026-12-28T14:04Z t2060-lists: on kit/t2060-lists with the lean (3 pt, the list's own padding; one constant ENDS in list.tsx beside its py class). Added: the icon grid scrolls its own row (the branch counted items as rows), a canvas entry List: a row at the edge without Files' copy, press_into_view checks. Hosted run to come. The question stays open.
- 2026-12-28T14:41Z t2060-lists: gh-52311841795 (old base): 3 faults seen red; three press checks were wrong in themselves (rows compared by count, a table row cut by only 4 pt, a grid item's own space) and are repaired on kit/t2060-lists-63. Rerun gh-52317673950.
- 2026-12-28T15:26Z In the merged head 931a5a008; its checks passed in gh-52317673950.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-31T00:53Z answered: Replied in line.
- 2026-12-31T00:53Z The owner, in the thread, 2026-12-31T00:53Z: "For the table, 3 is good. For the Files list, 4 is good. Can we standardize the larger list as a kit component too?"
  - 3 pt is on main since the 63rd build; 4 pt is what the app chooser's list has.
  - The component is T2834.
- 2026-12-31T02:33Z checked: Offer an isolated preview with enough rows to select a partly visible row by click or keyboard. Let the owner compare the space with the list’s bottom padding.
- 2026-12-31T02:33Z checked: After the design is approved, check a middle row, the final row and a fully visible row that should stay put. Tell Apps how the Open With list can use the result.
- 2026-12-31T02:33Z done

## Result

On main since the 63rd build: a row that is partly out of view comes in whole, with 3 pt to the edge, by a press as by the arrow keys, in the list, the table and the icon grid.

A middle row, the last row and a row that is whole already are checked.

The owner, 2026-12-31: "For the table, 3 is good. For the Files list, 4 is good. Can we standardize the larger list as a kit component too?" The larger list, with its 4 pt, is T2834.
