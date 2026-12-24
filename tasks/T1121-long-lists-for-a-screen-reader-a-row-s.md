---
id: T1121
title: Long lists for a screen reader: a row's true place, and the reader's step past the last row in view
status: in-progress
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-24T00:28Z
---

## Goal

A person who reads a long list with a screen reader cannot get past the rows near the view, and is told a wrong count.

Only the rows near the view are in the accessibility tree. Heard with VoiceOver on the macOS test VM on 2026-12-23 (T1084), the same before T1084's patch:

- In a list of 40 rows VoiceOver's own cursor stops at Item 12, the last row that exists.
- In a table of 30 rows it says "Row 11 of 13".

The plain arrow keys do go on past the edge: they move the selection, and the list scrolls.

**What to do** (kit coordinator, 2026-12-23):

1. Begin with what each platform's reader needs: the count and the place of a row it cannot see, and a way to ask for the next one, which scrolls it in. It matters on Linux just as much. A page or a long log entry, with what the public guidance of both platforms says.
2. Then the smallest change that does it.

**The coordinator's lean, not yet a decision:**

- A list states each row's place and its size. The lists already know how many rows they have. T1084's "0 of 0", which leaves the count unsaid, then goes.
- The reader's step past the last row scrolls, as the arrow keys do.

**Limits:**

- The template list with 12,000 rows must not send its rows to anybody.
- A change of the renderer is a patch under `kit/patches/rune/proposed/`, on top of T1084's.

## Done when

- [ ] A log entry or a page says what each platform's reader needs from a long list, with the public guidance of both, before any code.
- [ ] On macOS and on Linux a row says its true place and the list's true size, in a list, a table and a sidebar longer than its view.
- [ ] A reader's own step past the last row in view scrolls the list and comes to the next row, up to the last, and back up to the first.
- [ ] The template list of 12,000 rows does not send its rows to anybody: the number of rows told to a reader is measured, before and after.
- [ ] With no reader there is no more work done than before, counted.

## Log

- 2026-12-23T23:56Z started
- 2026-12-23T23:56Z Started. First the two platforms' public guidance and what our lists tell a reader today, on both; no code before that.
- 2026-12-24T00:03Z What the public standards say of rows that are not there. For the web, WAI-ARIA 1.2 and its mapping to each platform (Core-AAM 1.2).
  - When only some rows are present, each row states its true position and the set its true size: position and set size in a list, row index and row count in a table. -1 stands for a size that nobody knows.
  - On Linux these are object attributes: posinset and setsize, rowindex and rowcount. The table interface goes on giving the rows that are really there.
  - On macOS they are AXARIAPosInSet and AXARIASetSize, AXARIARowIndex and AXARIARowCount.
  - Neither standard says how a reader comes to a row that is not there. GTK has the same question open (its issue 6270): 25 children told, and row 100 selected.
  - Measured on the macOS test VM with T1084's module, 40 rows, VoiceOver's own cursor stepping down.
  - The means to scroll is there already and works. Asked from outside to scroll the last row into view, the list, the table and the sidebar all do, and the next rows come into the tree.
  - In the table and the sidebar VoiceOver asks for it by itself. The sidebar then jumps (10, 12, 15), just when rows leave at the top. The table stops at Item 11, the count it was told on the way in, though Item 12 is there.
  - In the list VoiceOver never asks, and stops at the last row told.
  - Guesses, to be tried one at a time in a window of my own: VoiceOver finds the next row by its number among the rows told, and keeps the count until it is told of a new one.
- 2026-12-24T00:21Z What VoiceOver needs from a long list, each point tried alone in a window of my own on the macOS test VM: 40 rows, of which only the 10 to 13 near the view exist. Both guesses of the entry before were tried; the second was wrong.
  - It scrolls by itself. On each row its cursor comes to, it asks for that row to be scrolled into view. Two rows kept past the edge are enough for it to find the next one.
  - Table and outline: it goes by the index a row states. With the true index it walked from the first row to the 40th and 18 rows back up, one at a time. With the row's place among those that exist, which is what ours state today, it skips a row and then sticks.
  - The count: it says the stated index plus one, of the holder's stated row count. Row 18 of 40 with both. With the index alone, Row 18 of 12, so the two go in together.
  - A list (AXList) has no index. VoiceOver keeps a number for its place among the children and never looks again. It sticks as soon as rows leave at the top. Tried and no help: an index on the row, a stated position, a scroll area around the list, and the notifications for a changed layout, a changed count, a new row and a gone row.
  - A list that counts all its rows and makes each when asked for: ruled out. VoiceOver reads all of them again at every step, which with 12,000 rows is just what must not happen.
  - A row of an outline with nothing inside it is walked and said: Item 12, row.
  - So on macOS a true index and a true count repair the table and the sidebar. The list needs another shape: rows of an outline, as the Mac's own lists have. That is asked of the kit coordinator.
  - Not known yet: what our rows state on Linux today, and what it costs.
- 2026-12-24T00:23Z Decided by the kit coordinator: on macOS a List of ours is told as an outline with rows, short ones too. Popups and other list boxes stay as they are. Three conditions.
  - A list in which nothing can be chosen states no selection.
  - A row says its label once, then its place. Row 4 of 40 replaces the count and does not join it.
  - The check walks a list of 12,000 to the end and back, with the number of rows VoiceOver asks for at a step written down and bounded.
  - The order: first the true index and count in tables and the sidebar, with position and set size on Linux, which can land by itself. Then the list on macOS.
  - Also tried: a hole in the indexes does not stop VoiceOver, so a sidebar's group headings can be left out of the count.
  - The plan for the first piece: the renderer numbers only direct children of its virtual list, and ours sit in a slot of their own. It is to look through the slot, in the tree that is built only for a reader.
- 2026-12-24T00:28Z The first piece is written, on kit/t1121-long-lists (c5cc9247f, on top of T1084's branch).
  - A renderer patch, virtual-row-places-in-slots.patch, to go after T1084's. A row's place is looked for through the boxes around it. On macOS a table and an outline state index and count from it.
  - On our side a template list can name the field that says whether a row counts. The sidebar uses it for its headings.
  - A Linux check, assistive.rows, on a new test app: 12,000 rows in a list and a table, 60 in a sidebar. It wants true places and sizes, at most 40 rows told at once, and a walk past the edge, to the end and back.
  - A unit test in the core, and the documents.
  - Running: gh-51473270399 on Linux, the new check first without the new patch, where it has to fail, then with it.
  - Cost with no reader, read in the code and not measured: the places are only worked out while something reads. A list with headings looks once at each record's field when it is built again. That is our sidebar alone.
