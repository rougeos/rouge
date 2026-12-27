---
id: T1121
title: Long lists for a screen reader: a row's true place, and the reader's step past the last row in view
status: done
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-24T05:05Z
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

- [x] A log entry or a page says what each platform's reader needs from a long list, with the public guidance of both, before any code.
- [x] On macOS and on Linux a row says its true place and the list's true size, in a list, a table and a sidebar longer than its view.
- [x] A reader's own step past the last row in view scrolls the list and comes to the next row, up to the last, and back up to the first.
- [x] The template list of 12,000 rows does not send its rows to anybody: the number of rows told to a reader is measured, before and after.
- [x] With no reader there is no more work done than before, counted.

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
- 2026-12-24T00:49Z Linux, one hosted job (gh-51473270399, c5cc9247f): the first piece holds there.
  - Without the renderer's new patch the three new checks fail: a row of the long list, table and sidebar states no place at all.
  - With it all three pass. The list tells 25 to 28 rows of 12,000 at a time, the table 24 to 26, the sidebar 21 to 26 of 60, each with its true place and the true size, at the start and at the end.
  - Nothing else moved: 37 reader checks, the two stored trees the same (114 and 312 objects), 439 checks of lists, tables, menus and the desktop, and core's unit tests, no failure.
  - Next: a macOS trial of both patches.
- 2026-12-24T00:58Z The list on macOS, tried in a window of my own on the test VM before any code. What an outline's row must hold for VoiceOver to say what it says today:
  - With a title, a line under it and a count inside, VoiceOver says the first text only. The row's own label (Bravo, 2 unread) is lost.
  - With nothing inside, it says the label and then a word for the role: Bravo, 2 unread, outline row.
  - With nothing inside and no words for the role: Bravo, 2 unread. The same with the arrow keys and with VoiceOver's own cursor, which then stands on the row itself, asks it to scroll into view and can press it.
  - So the plan: on macOS a list box over a template list is told as an outline, its options as rows with nothing inside. That is a rule in our core beside the one for a select's list. The renderer needs one line: a row with nothing inside says no word for its role.
  - The first condition holds as things are: a list where nothing can be chosen is no list box of ours, and keeps its role.
- 2026-12-24T01:11Z Heard with the first trial's module (run 51476721754, 54 PASS, no failure, one known), and it is not enough for a table: VoiceOver walks a sidebar of 60 row by row, but in the table of 12,000 it stops at Row 19, the moment Row 1 leaves the tree.
  - The cause, reproduced in a window of my own: VoiceOver takes the index of the first row told and counts on from there. Our table's header is told as a row and never leaves, so with it at the front the count is wrong as soon as Row 1 is gone.
  - With the header given as the table's header and not as a row, as the system's own tables do, my table is walked down and all the way back.
  - Our own check passed, because it looked for the index among all the rows told. It will now go from the first row, as VoiceOver does.
  - So the macOS half of the header's point in T1122 comes into this patch: the header is no row, and the first row is the first.
  - Entering the sidebar on a selected row says Row 3 of 60.
- 2026-12-24T01:15Z The first piece is repaired and pushed (kit/t1121-long-lists, df69a0dda): a table's header is no row on macOS.
  - The Mac's own table was heard beside it: it enters on Row 1 of 4, and VoiceOver's cursor does not go from the first row up to the header either.
  - Our check now goes as VoiceOver does, by the index of the first row told, and wants the header apart.
  - The second piece is written too (kit/t1121-mac-lists, 8a902e1b1): on macOS our lists are outlines. The core's unit tests pass on Linux (gh-51478370698), and the backend builds there.
  - Running: a macOS trial that walks all 12,000 rows of the list, still with the header as it was (51478726857); and a job on Linux that counts what is done while nothing reads (gh-51480729145).
- 2026-12-24T01:24Z What is done while nothing reads, counted on Linux (gh-51480729145): 120 scrolls through the long list, table and sidebar.
  - With no reader: no element visited for a reader, no row looked up, no place asked. One thing was still done: the sidebar's 62 records were gone through once, to find the headings that do not count.
  - That is repaired: they are looked for when a reader first asks (8aee692cf).
  - With a reader: 978 elements visited at the start, 3,147 after the 120 scrolls; 52 more places asked.
  - A second finding, from a window of my own on the macOS test VM: VoiceOver's command for a table's headers answers "No header available" unless the header is a group, as in the Mac's own table. As a group it is found: "In headers". Ours is a group now, in the same patch.
  - Both are merged into the second piece (58f8548d5). Running: both pieces on Linux with the count again (gh-51482081293).
- 2026-12-24T01:29Z macOS trial 2 is read (51478726857, on 96a95ca0d): 56 PASS, 0 FAIL, 1 KNOWN (T621, older).
  - The list as an outline, walked as VoiceOver's cursor goes: all 12,000 rows down to Row 12000 and all the way back to Row 1. At most 26 rows were told at any moment.
  - A step takes 23 ms on the way down and 31 ms on the way up. The way up is slower, and I do not know why yet.
  - Its rows hold nothing and have no words for their role, so the name alone is said.
  - It still had the table's header as a row. Trial 3 has the header as a group and is started.
- 2026-12-24T01:33Z Heard on the macOS test VM with trial 2's module: the long list, as an outline.
  - Stepping into it says "In Long list, table, Row 3 of 12,000 Row 3, Row 3". Each step after it says the row's name alone: "Row 4", "Row 5".
  - VoiceOver's own cursor went from Row 3 to Row 27, past the last row in view (Row 17), and back up to Row 5. The list scrolled with it both ways.
  - The place is said on stepping in, not at each row, as in the Mac's own table. On stepping in, the row's name is said twice: once as the selected row, once as the row the cursor is on.
- 2026-12-24T01:41Z Both pieces on Linux are read (gh-51482081293, on 58f8548d5, all three patches).
  - The reader checks, tables, menus over a table and the main part: 225 PASS, 0 FAIL. The core's unit tests pass (369, 3, 23, 11).
  - What is done while nothing reads, counted again over 120 scrolls: nothing. No element visited, no row looked up, no place asked, and the sidebar's records are no longer gone through.
  - With a reader: at most 28 of the list's 12,000 rows are told.
  - A difference to know: stepping into a table or a sidebar VoiceOver says "selected" after the row. In a list it does not, since the row holds nothing. Passing over a selected row says it in none of the three, and not in an AXList before either (each tried in my own window).
- 2026-12-24T01:41Z checked: A log entry or a page says what each platform's reader needs from a long list, with the public guidance of both, before any code.
- 2026-12-24T01:41Z checked: With no reader there is no more work done than before, counted.
- 2026-12-24T01:43Z The number of rows told on macOS, before the patches and after, in the same window with 17 rows in view: list 19 and 19, table 19 with its header and 19, sidebar 17 and 17. No row more is told than before. On the way through the whole list it is at most 26.
- 2026-12-24T01:43Z checked: The template list of 12,000 rows does not send its rows to anybody: the number of rows told to a reader is measured, before and after.
- 2026-12-24T02:04Z macOS trial 3 is read (51482869239, on ae950fe42; the header as a group): 55 PASS, 1 FAIL. The failure is the check's own: it took the header's group for a level between the table and its rows. Repaired.
  - In it the table of 12,000 has 12,000 rows and no more, and the whole list was walked again, down and back, with at most 26 rows told.
  - Heard on the macOS test VM with that module:
  - The long table is walked past the last row in view, to Row 27, and back up. Stepping in says "Row 3 of 12,000 Name Row 3, selected". Before, it stuck at Row 19 and counted the header.
  - Control-Option-Shift-Backslash goes to the header ("Name, cell, In headers"), Control-Option-Space there sorts, and the same command goes back to the row. The short sidebar says "Row 1 of 4".
  - A fault found, older than this task: a sidebar whose items have no icon is walked but not said. The room kept for the missing icon was told as an empty group, and VoiceOver reads a row by the first thing in it.
  - Repaired in the framework: an icon with no glyph is told as nothing. The check now wants each row to begin with its name. Not run yet.
- 2026-12-24T02:07Z macOS trial 4 is read (51486934688, the check repaired): 55 PASS, 0 FAIL, 1 KNOWN (T621, older). Without the walk of the whole list the part takes 34 s.
  - Trial 5 is started with the icon's repair (an icon with no glyph is told as nothing), and a Linux job on the same head (gh-51488180303).
- 2026-12-24T02:24Z checked: On macOS and on Linux a row says its true place and the list's true size, in a list, a table and a sidebar longer than its view.
- 2026-12-24T02:24Z checked: A reader's own step past the last row in view scrolls the list and comes to the next row, up to the last, and back up to the first.
- 2026-12-24T02:24Z Done on this side, all five items. The branch to land is kit/t1121-mac-lists (b6fc27c4c); it holds the first piece too.
  - macOS trial 5 (51488327739): 55 PASS, 0 FAIL, 1 KNOWN (T621, older). Each row of the long list, table and sidebar begins with its name.
  - Heard with its module: the sidebar without icons says each row, from Row 3 to Row 21 past the last one in view, and back up to Row 5. Stepping in says "Row 3 of 60 Row 3, selected".
  - Linux (gh-51488180303, on b6fc27c4c): 340 PASS, 0 FAIL over the reader checks, tables, lists and the main part; the core's unit tests pass; the two stored trees are unchanged.
  - Not verified: a real screen reader on Linux (tried next, under T1122), the renderer's own tests (written, never compiled here), a Mac with an x86 processor.
- 2026-12-24T02:38Z Received by the kit coordinator (2026-12-24, #9186): both pieces land together, b6fc27c4c, in the seventh tree. The two new patches are read before they go on the renderer's next pin.
- 2026-12-24T03:17Z blocked: Finished. Waits for the kit coordinator's reading of its renderer patches, and for the pin that carries them.
- 2026-12-24T03:28Z Accepted by the kit coordinator (2026-12-24, #9296): in the joint tree kit/joint-g1, with its patches in the pin. The task closes when that tree lands.
- 2026-12-24T03:28Z blocked: Accepted. Closes when the joint tree kit/joint-g1 lands.
- 2026-12-24T05:05Z done

## Result

On main in 047e05c9e; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS), the reader checks on macOS among them.
