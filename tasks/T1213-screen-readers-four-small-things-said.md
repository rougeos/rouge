---
id: T1213
title: Screen readers: four small things said wrongly in lists, the app grid and table headers
status: in-progress
owner: t1213-reader-words
area: kit
created: 2026-12-24
updated: 2026-12-24T04:16Z
---

## Goal

With T1084, T1121 and T1122 a screen reader says the right rows in our lists, tables and the launcher. Hearing it with real ones, Orca on Linux and VoiceOver on macOS, left four small faults:

- Orca says "List with 1 item" for a list that has more.
- Orca says "table with 1 row 0 columns" for the launcher's grid of apps.
- VoiceOver does not repeat a typed letter while a result under the field is named.
- VoiceOver says "cell" for a table's header, where a table of the Mac's own says "sort button".

None of them keeps anybody from an app. Each makes a person doubt what they hear.

## Done when

- [ ] Orca reads the launcher's app grid with its true rows and columns, or as a list with its true count; heard in the hosted job
- [ ] Orca's count of a list's items is the list's own, or it is shown why it says 1 and what would change it
- [ ] On macOS a typed letter is said also while a result under the field is named, or it is shown that the Mac's own search fields do not say it either
- [ ] A table's sortable column header is told to VoiceOver as what the Mac's own tables tell
- [ ] Each repair has a check that was seen to fail without it; Linux and macOS

## Log

- 2026-12-24T04:06Z assigned: t1213-reader-words
- 2026-12-24T04:07Z started
- 2026-12-24T04:10Z Branch kit/t1213-reader-words from kit/joint-g1. Read from the code, to be confirmed by a tree dump with Orca's own counting code (job gh-51506598984):
  - the list: the template list's scroll view is a box of its own to a reader, so the list has one child;
  - the grid: the tiles are buttons directly under the rows, with no gridcell, so the table has no columns.
  - Search field (fault 3): Apple's public sample of a field with suggestions keeps the keyboard focus on the field; our renderer moves the reader's focus to the named result. No public text says what VoiceOver echoes there.
- 2026-12-24T04:16Z Cause of 1 and 2 confirmed in the AT-SPI tree (gh-51506598984). Commit e253c784d:
  - the list: a list box never reports its own size, and Orca counts the first row's siblings (its slot, 1). Proposed patch linux-list-box-size;
  - the grid: each tile in a gridcell (appGrid.tsx);
  - the header: proposed patch voiceover-sort-button-macos.
  - Job gh-51507595509 runs assistive with both Linux faults in and then repaired, and listens with Orca.
