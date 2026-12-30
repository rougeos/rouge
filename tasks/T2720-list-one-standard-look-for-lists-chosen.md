---
id: T2720
title: List: one standard look for lists, chosen with the owner
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T04:18Z
parent: T282
---

## Goal

A standard look for lists: one style that setup, Settings and the apps use, decided with the owner on real content.

The owner, 2026-12-30, on T497: "The style of lists is still weird. Is there another agent working on this standard component or should we decide the actual style here?"

Nobody was. It is decided here, so that setup's own round goes on without waiting.

The places to judge it in: setup's lists of cities, languages, keyboards and Wi-Fi networks, a list in a window of Settings, and a list in a dialog.

## Done when

- [ ] The owner has compared a few looks on real content, in light and dark, and chosen one
- [ ] The chosen look is the library's own, with its rules in kit/design, and nobody has to style a list for themselves
- [ ] Setup, Settings and the dialogs use it, seen in pictures

## Log

- 2026-12-30T04:15Z started
- 2026-12-30T04:18Z Why setup's lists look weird today (read from the code of kit/t497-round5 and list.tsx):
  - Box in a box: the list sits in a gray box with 8 pt padding and then adds its own 10 pt at the sides and 3 pt at the ends, so the selection is 18 pt from the sides and 11 pt from the top. The rows look adrift.
  - Corners do not nest: box radius 12, selection radius 8, at unequal distances.
  - Edges do not line up: row text starts 24 pt inside the box, the search field's own text about 32 pt.
  - The cut last row ends 8 pt short of the box's edge, on a hard line with gray under it.
  - Without focus the selection is a gray pill on a gray box.
  - 34 pt rows with 13 pt text and no separators or icons read as loose text in a gray slab.
