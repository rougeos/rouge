---
id: T1953
title: List — Leave space below a row scrolled into view
status: in-progress
owner: t1953-list-room
area: kit
created: 2026-12-27
updated: 2026-12-27T05:29Z
parent: T644
---

## Goal

Show the owner how a standard list scrolls when selecting a row that is partly below the viewport. Try leaving the same space below the revealed row as at the bottom of the list.

Owner, 26 December 2026 in T644

“For the standard list control we use: when selecting an item that's partly out of scroll, and we scroll into view, it shouldn't align the bottom edge with the bottom of the scrollview, but instead add an extra space, probably to match our bottom padding. We can have a dedicated task for that so that I can properly test it in isolation.”

In Files’ Open With sample on kit/t644-open-choice, select a partly visible row in the long list. AppChoiceList uses TemplateList and native.show with the chosen key. Check the standard List and its shared selection code separately.

## Done when

- [ ] Offer an isolated preview with enough rows to select a partly visible row by click or keyboard. Let the owner compare the space with the list’s bottom padding.
- [ ] After the design is approved, check a middle row, the final row and a fully visible row that should stay put. Tell Apps how the Open With list can use the result.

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
