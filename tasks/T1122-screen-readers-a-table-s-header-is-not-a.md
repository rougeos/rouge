---
id: T1122
title: Screen readers: a table's header is not a row of the count, and a result chosen under a search field is said
status: in-progress
owner: t535-overlay-surfaces
area: kit
created: 2026-12-23
updated: 2026-12-24T01:47Z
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
