---
id: T1122
title: Screen readers: a table's header is not a row of the count, and a result chosen under a search field is said
status: done
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-24T05:05Z
---

## Goal

Two faults heard with VoiceOver on the macOS test VM on 2026-12-23, during T1084. Both are older than its patch.

1. **A table's header counts as a row.** VoiceOver says "Row 3 of 5" for the second row of four. The Mac's own table says "Row 1 of 4" for its first.
2. **A result chosen under a search field is not said.** The focus is in the field, the arrow keys move the selection in the list below, and VoiceOver says nothing.

The second matters for the launcher: the chosen result is not said while the person types (kit coordinator, 2026-12-23).

This comes after the task for long lists. What Linux says in both cases is not known yet.

## Done when

- [x] In a table with a header a reader says the first row as the first, and counts the rows without the header, as the Mac's own table does.
- [x] A result that the arrow keys choose under a search field is said while the focus stays in the field, in the launcher too.
- [x] The reader checks on macOS and Linux pass, with a check for each of the two.

## Log

- 2026-12-24T01:47Z started
- 2026-12-24T01:47Z Begun beside T1121's last macOS run. First what Linux is told today, before any change: a table's row count, its header and its first row; and a result that the arrow keys choose under a field.
  - A test app for it is pushed (kit/t1122-chosen-result). It is made as the launcher is: the field names the chosen result with aria-activedescendant.
  - The macOS half of the header is in T1121's first patch already: the header is no row there, but a group.
- 2026-12-24T02:07Z What the two platforms are told and say today, with a field that names its chosen result (aria-activedescendant), which is how the launcher is made.
  - macOS, heard on the test VM: each arrow key says the result, "Bravo, (2 of 4)". A letter typed says the new first result, "Alpha, (1 of 3)". The focus stays in the field.
  - Linux, read from outside (gh-51485533750): each arrow key tells the result as focused and selected, and the letter typed is told as a change of the field's text.
  - So a result under a field is said where the field names it. What was silent was a window of my own that did not. The launcher names it already.
  - One thing it costs on macOS: while a result is named, VoiceOver echoes no typed letter and no movement of the caret, since the reader's focus is on the result.
  - The header on Linux: each row states its place without it (1 of 4), but the table's own count says 5 rows, header and all. What a real reader on Linux makes of that is next: I try Orca in a hosted job.
- 2026-12-24T02:45Z Heard on Linux with a real screen reader, Orca 50.3 in a hosted job (gh-51492368071; the first try, gh-51491076801, could not start it).
  - Right already: a result chosen under the field is said while the focus stays in the field: Results, List with 4 items, Alpha, then Bravo and Charlie at the arrows. A list and a sidebar say each row.
  - Two faults in a table:
  - its count takes the header in (table with 5 rows, for four);
  - its rows are not said at all when the arrows move. The renderer tells a selection change only for an item, and a table's row is not one.
  - Both are the renderer's part on Linux: a proposed patch for each, with its test. Each is heard with Orca before and after.
- 2026-12-24T02:50Z Two patches for the renderer written, Linux only: linux-table-row-selection (a table tells its reader when another row is selected) and linux-table-header-apart (its rows are counted without the header).
  - A check for both: assistive.table.
  - Commit a887528b7. The job that builds them, runs the checks and listens with Orca again is running: gh-51494952363.
- 2026-12-24T03:01Z Both platforms checked.
  - Linux, gh-51494952363 on a887528b7 with the two new patches: every check of assistive and of table-open passes (31), assistive.chosen and assistive.table among them.
  - Orca, by the time of each word: Short table, table with 4 rows 2 columns, Alpha 5, then Bravo 5 and Charlie 7 at the arrows. The long table: table with 12000 rows, then every row of 22 arrow presses. Before the patches: table with 5 rows, table with 25 rows, and no row at all.
  - macOS, run 51493694406: 56 pass, 0 fail, 1 known (T621), os.mac.reader-rows.chosen among them. Its first run failed (51491976022): the check asked before the app had built its tree. The check waits now.
  - Left: to hear the launcher itself.
- 2026-12-24T03:03Z Hearing the launcher itself: its panel as it ships, in a window of its own, from a trial tree of main with this task's branch in it (kit/t1122-launcher-trial, never merged). Job gh-51496846763. It also builds the five patches on main's present pin.
- 2026-12-24T03:12Z checked: In a table with a header a reader says the first row as the first, and counts the rows without the header, as the Mac's own table does.
- 2026-12-24T03:12Z checked: A result that the arrow keys choose under a search field is said while the focus stays in the field, in the launcher too.
- 2026-12-24T03:12Z checked: The reader checks on macOS and Linux pass, with a check for each of the two.
- 2026-12-24T03:12Z Finished on the agent's side; it waits for the coordinator's review.
  - The launcher itself, heard with Orca on Linux (gh-51496846763, its shipped panel in a window of its own): t typed, Results, List with 2 items, Task Manager; Down, Tasks; Up, Task Manager; Escape, Search; w typed, Web. In the grid the arrows say Files, then Settings. The focus stays in the field.
  - The same job built the five patches on main's present pin: all 10 checks of assistive pass, assistive.chosen and assistive.table among them.
  - A correction to the entry before: 23 arrow presses in the long table, not 22.
  - Not heard: the launcher over its real surface under our compositor, and VoiceOver on the launcher, which no Mac runs. On macOS the made-up field and results of the check were heard.
  - Small things found, not started:
  - On Linux Orca says List with 1 item for a List over a template list, however long: the rows are not the list's own children there.
  - It says table with 1 row 0 columns for the launcher's grid of apps, whose tiles are buttons.
  - VoiceOver does not repeat a typed letter while a result is named, and says cell and not sort button for a table's header.
- 2026-12-24T03:17Z blocked: Finished on the agent's side. Waits for the kit coordinator's review, and for a renderer pin with its two Linux patches.
- 2026-12-24T03:28Z Accepted by the kit coordinator (2026-12-24, #9296). It is in the joint tree kit/joint-g1 with T1084 and T1121, whose pin carries the five patches; the task closes when that tree lands.
  - The set-up on the macOS test VM is cleared: its folder and its session are gone, and nothing else there was touched.
- 2026-12-24T03:28Z blocked: Accepted. Closes when the joint tree kit/joint-g1 lands.
- 2026-12-24T05:05Z done

## Result

On main in 047e05c9e; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS), the reader checks on macOS among them.
