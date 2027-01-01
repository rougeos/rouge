---
id: T2720
title: List: one standard look for lists, chosen with the owner
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T12:04Z
waiting: the owner
parent: T282
preview: canvas kit/t2720-list-look: Lists: B with rows as high as the field; Lists: B with rows as high as the field, other lists; Lists: time zone; Lists: Wi-Fi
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
- 2026-12-31T11:56Z owner: Can we try an option that's like A but with a little more padding?
- 2026-12-31T11:57Z agent, state: seen, adding that option
- 2026-12-31T11:58Z agent, iteration 2: A with more padding is there, beside A as it was. Open "Lists: A with more padding".
  - A has 4 points between the box and its rows. A2 has 6, A3 has 8.
  - The box's corners grow with it, so they stay even around the selection. Rows and text are the same in all three.
  - "Other lists" shows the same three with languages, Settings and a long list.
  - If you want a lean: A2. The selection gets room to breathe, and the box still reads as one piece with the search field above it.
  - Your turn: A2, A3, or something between or beyond?
- 2026-12-31T12:01Z owner: - Lists with icon doesn't have enough gap betwen icon and content.
  - And let's go with the B settings look. But let's try a version where we match the row height to the input above? (in large size).
- 2026-12-31T12:02Z agent, state: seen, drawing B with rows as high as the field
- 2026-12-31T12:04Z agent, iteration 3: B with rows as high as the field is there, beside B as it was. Open "Lists: B with rows as high as the field".
  - B2's rows are 28 points, the height of the large field. B's are 40.
  - Names, icons and the box's corners now line up with the field above.
  - Icons have 8 points to the text, they had about 3. The lines between rows start at the text, as in Settings.
  - Rows with a second line under the name stay at 40, as two lines do not fit in 28.
  - My lean: B2 in setup, dialogs and beside a search field. Settings keeps its taller rows, because they hold switches and menus.
  - Your turn: is B2 the one, and may Settings keep 40?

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
- 2026-12-31T11:58Z preview: canvas kit/t2720-list-look: Lists: A with more padding; Lists: A with more padding, other lists; Lists: the looks side by side; Lists: time zone; Lists: Wi-Fi; Lists: three rows in a dialog; Lists: as setup has it today
- 2026-12-31T11:58Z The owner, 2026-12-31 11:56Z, on iteration 1, word for word: "Can we try an option that's like A but with a little more padding?"
  - Added A2 (6 pt around the rows) and A3 (8 pt), the box's corner 14 and 16 pt for a selection of 8. Looked at off screen, light and dark, at 1x and 2x.
- 2026-12-31T12:04Z preview: canvas kit/t2720-list-look: Lists: B with rows as high as the field; Lists: B with rows as high as the field, other lists; Lists: time zone; Lists: Wi-Fi
- 2026-12-31T12:04Z The owner, 12:01Z: "Lists with icon doesn't have enough gap betwen icon and content." and "let's go with the B settings look. But let's try a version where we match the row height to the input above? (in large size)."
  - Chosen: look B. Drawn: rows of 28 pt beside those of 40.
