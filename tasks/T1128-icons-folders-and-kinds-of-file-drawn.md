---
id: T1128
title: Icons: folders and kinds of file, drawn with more detail at the sizes Files shows them
status: in-progress
owner: t224-icons
area: kit
created: 2026-12-24
updated: 2026-12-24T00:38Z
parent: T775
---

## Goal

The owner, 2026-12-24, on Files' views (T775): "Also, I think we'll need more detailed icons for folders and files. Can you get astra to draw a set a various sizes, vaguely consistent with the lucide style."

One set for the whole desktop: Files, its dialogs, Quick Look and the dock's folders.

- Kinds, first: folder, a plain file, image, archive, text, PDF. Text and PDF share one drawing today.
- Then, where they come out well: app, audio, video, sheet, slides, code.
- Sizes: 16 in the rows of the list and the columns, 64 in the columns' detail, 96 in the grid. A drawing for each size, not one stretched: more detail as it grows.
- Colors: a folder has the accent; a document has a quiet color, and the ink of its row when it is selected.

Apps puts them in Files' real views and judges them there (T1126). The round with the owner stays in T775's thread.

## Done when

- [ ] A sheet with every kind at every size, on white, on a selected row and on dark, at scale 1 and 2, looked at by the coordinator, then by Apps in Files' three views
- [ ] The owner has said yes to the look, in T775's thread
- [ ] The drawings are in the icon library with their sources, one name a kind, the right drawing chosen by size, and today's controls unchanged until then
- [ ] What they cost: the library's size, and a grid of 200 icons' first frame

## Log

- 2026-12-24T00:11Z started
- 2026-12-24T00:11Z Started. First: what Files draws today, how the icon library draws at each size and which colors it takes; then the brief for the outside drawing harness.
- 2026-12-24T00:16Z The brief is with the outside drawing harness (Astra), which is drawing now: six kinds, three sizes, three takes (solid tones; line and tint; cut shapes).
  - one ink at three strengths, so that the accent, dark and a selected row come from the tokens; our icon element already draws one ink at two strengths
  - the sheet is ready and draws in our own renderer, off screen: rows at 16 at rest and selected, tiles at 64 and 96, a selected tile, light and dark
  - today's icons on it, to compare with: at 96 they are flat gray slabs, and text and PDF are one drawing
- 2026-12-24T00:38Z Astra drew three takes of the six kinds at 16, 64 and 96. None went on as drawn: I kept two families, corrected them and chose "line", an outline with a pale fill.
  - Corrected: the folder's front is solid with a sheet of paper behind it, the zip is on the page's middle, the image at 16 has a landscape of its own on whole pixels, and no two layers of ink overlap (the gray is translucent, so an overlap showed darker).
  - It uses two strengths of one ink, full and 30%, which our icon element already draws.
  - At 16 a PDF has a solid band and a text has three lines; today they share one icon.
  - Seen in our renderer off screen, light, dark and selected, at scale 1 and 2. Not seen: Files' own views, Linux.
  - The sheet is with the coordinator. The other kinds (app, audio, video, sheet, slides, code) wait for a word on the look.
