---
id: T523
title: Table body text contrast and vertical padding
status: in-progress
owner: table agent (t521-table)
area: kit
created: 2026-12-22
updated: 2026-12-22T15:00Z
parent: T484
---

## Goal

The owner, 2026-12-22, on Files T484

“Let's have the table content text be white, not grey (change base component).”

“The table should have a little bit of y padding (change base component).”

## Done when

- [ ] Apply the agreed text contrast and a small vertical inset to the base Table, preserving selection readability in both appearances.
- [ ] Coordinate the final values with Files T484 and check alignment, scrolling and row hit testing.

## Log

- 2026-12-22T14:53Z started
- 2026-12-22T14:53Z Taken by the kit coordinator and given to the agent already in the table's file (T521), on the same branch, so that one run checks both.
  - The coordinator's reading of the owner's two remarks, for the base table:
  - (1) Content text: every cell's text is the primary text color (white in dark, black in light). The column's lighter tone, added on 2026-12-18 at the owner's earlier request for Files, goes: the owner's newer word replaces it, and it fits 'fewer grays'. A selected row keeps its ink; a disabled row keeps its dimmed text.
  - (2) A small inset above the first row and below the last, inside the scrolling content, so rows scroll under the header as today; the value is settled with the Files preview.
  - The same answer in the Files thread also says: "The folders should be a different colors than the files." That needs the base table to let a column give its icon a tone by row; taken here too, as a fixed set of named tones (primary, secondary, accent), never a free color.
- 2026-12-22T14:54Z assigned: table agent (t521-table)
- 2026-12-22T14:54Z The Files preview (iteration 3 of T484) shows the owner: a 4 pt inset above and below the list, rows of 26 pt instead of 24, every column primary, and an accent icon for folders with secondary for the rest.
  - 'A little bit of y padding' can mean the inset, taller rows, or both: the base takes the inset now; its row heights stay until the owner says, and the preview's 26 pt uses the table's existing row height prop.
- 2026-12-22T14:56Z started
- 2026-12-22T15:00Z The owner, 2026-12-22T14:58Z, in the Files thread (T484), after seeing a 4 pt inset with 26 pt rows:
  - "More y padding."
  - "Have the table bounce scroll always."
  - The coordinator's decisions for the base: the inset is one fixed value, not a prop, now 8 pt, and follows what the owner settles; the base's row heights stay, the 26 pt being Files' own; Files sets the table's existing bounce prop.
  - Whether bounce becomes the base table's default waits on one measurement: a short table with bounce on inside a scrolling page must still let the page scroll.
