---
id: T2720
title: List: one standard look for lists, chosen with the owner
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T04:21Z
waiting: the owner
parent: T282
preview: canvas kit/t2720-list-look: Lists: the looks side by side; Lists: languages, Settings and a long list; Lists: time zone; Lists: Wi-Fi; Lists: three rows in a dialog; Lists: as setup has it today
---

## Goal

A standard look for lists: one style that setup, Settings and the apps use, decided with the owner on real content.

The owner, 2026-12-30, on T497: "The style of lists is still weird. Is there another agent working on this standard component or should we decide the actual style here?"

Nobody was. It is decided here, so that setup's own round goes on without waiting.

The places to judge it in: setup's lists of cities, languages, keyboards and Wi-Fi networks, a list in a window of Settings, and a list in a dialog.

## Thread

- 2026-12-30T04:21Z agent, iteration 1: Today's list looks odd because it sits in a gray box with uneven gaps around the selection, its corners and text don't line up with the box or the search field, and the last row is cut short of the edge.
  - Four looks: A, a quiet filled box; B, the Settings card with lines between rows; C, no box; D, search and list in one outline. I lean to A, because it keeps the list a clear place to choose from and everything lines up with the field above.
  - your turn: which look, or what would you change?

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
- 2026-12-30T04:21Z preview: canvas kit/t2720-list-look: Lists: the looks side by side; Lists: languages, Settings and a long list; Lists: time zone; Lists: Wi-Fi; Lists: three rows in a dialog; Lists: as setup has it today
- 2026-12-30T04:21Z Iteration 1 posted (commit 42a53e7474, kit/t2720-list-look). Looks A quiet well, B Settings card, C no box, D one piece, on a copy of list.tsx in kit/apps/prototypes/lists (library unchanged). Looked at off-screen at 1x and 2x, light and dark. Not shown: the material background (setup's panel on that branch is opaque), a real Dialog or Settings window (panels stand in), a sidebar or Files columns (they keep their look; none of A to D would be applied there).
