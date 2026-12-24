---
id: T1122
title: Screen readers: a table's header is not a row of the count, and a result chosen under a search field is said
status: in-progress
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-24T02:07Z
---

## Goal

Two faults heard with VoiceOver on the macOS test VM on 2026-12-23, during T1084. Both are older than its patch.

1. **A table's header counts as a row.** VoiceOver says "Row 3 of 5" for the second row of four. The Mac's own table says "Row 1 of 4" for its first.
2. **A result chosen under a search field is not said.** The focus is in the field, the arrow keys move the selection in the list below, and VoiceOver says nothing.

The second matters for the launcher: the chosen result is not said while the person types (kit coordinator, 2026-12-23).

This comes after the task for long lists. What Linux says in both cases is not known yet.

## Done when

- [ ] In a table with a header a reader says the first row as the first, and counts the rows without the header, as the Mac's own table does.
- [ ] A result that the arrow keys choose under a search field is said while the focus stays in the field, in the launcher too.
- [ ] The reader checks on macOS and Linux pass, with a check for each of the two.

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
