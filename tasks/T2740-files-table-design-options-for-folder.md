---
id: T2740
title: Files table: design options for folder and file icons in selected rows
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T06:59Z
blocked: waiting for the owner's choice among A to D (in the thread)
preview: canvas kit/t2740-selected-icons: Icons on selected rows
---

## Goal

Owner feedback (2026-12-29):
"The look of folders when item is selected in table in Files is weird. Have a task dedicated to multiple options. File icons also gain a weird border."

Create a dedicated visual design round in Open Preview showing multiple clear side-by-side options for folder icons and file icons inside selected rows of a Files table (in both light and dark modes, and across accent colors):

- Diagnose and compare clean options for how folder icons should look on a selected table row (so they look natural, crisp, and legible against the selection fill without looking odd or washed/clashing).
- Diagnose why file icons gain a weird border when their table row is selected (check Table row icon styling / Files icon wrapper / stroke/tint inheritance on selected rows) and show clean options without the unintended border.
- Present 3-4 distinct side-by-side options in Open Preview over a realistic Files table (folders + different file types, selected and unselected, light and dark) for the owner to choose from.

## Thread

- 2026-12-30T06:56Z agent, iteration 1: "Today" is how it looks now. A to D are four ways to get rid of the border around files and the white folder. I recommend B: the folder stands out and stays the color you chose. Which one do you want?
- 2026-12-31T06:51Z agent: The question again, with what each choice does. In the list view of Files, a selected row takes your accent color, yellow for you. On it, a file's icon seems to have a dark border and a folder turns almost white: you called both weird. Open Preview shows today's look and four others, light and dark, and in other accent colors.
  - A, Own Colors: folders and files look as they do in a row that is not selected
  - B, Darker Folder: the folder is a darker shade of its color, so it stands out from the row (my pick)
  - C, Flat: every icon is a simple shape in one color
  - D, Plate Behind: each icon stands on a small plate of its own
  - The dark border around files is gone in A, B and C
  - Your turn: A, B, C or D?
- 2026-12-31T06:59Z agent, state: no answer needed: this is the same as in T1128, where newer drawings of folders and files on a selected row are up. It is asked there only; the four ways here stay as a reference

## Done when

- [ ] Root cause of the weird border on selected file icons and the odd selected folder icon look in Files table is identified
- [ ] Dedicated Open Preview canvas entry compares multiple side-by-side options for selected folder and file icons in light and dark modes
- [ ] Owner chooses the preferred look, and the approved fix lands cleanly on main with checks

## Log

- 2026-12-30T06:38Z assigned: kit-coordinator
- 2026-12-30T06:39Z started
- 2026-12-30T06:40Z Where it comes from, traced by Apps, to be confirmed in pictures:
  - the edge around a file: a plain file's drawing keeps its dark edge on the selection's color, and a photograph gets a hairline of the table's own
  - the folder: on the selection's color it changes to an almost white front with deep walls
- 2026-12-30T06:49Z preview: canvas kit/t2740-selected-icons: Icons on selected rows
- 2026-12-30T06:49Z Cause found (read and seen off screen):
  - A plain file: drawn-icons.ts:34 ignores isOnAccent, so the small sheet keeps its 34% dark edge (file-drawing.ts, smallFileSvg). On the accent it turns into an olive ring, which reads as a border.
  - A folder: on the accent it is drawn with selectedFolderColors (folder-colors.ts), an almost white front and deep walls.
  - A thumbnail also has a faint hairline (table.tsx, Picture, border-line-2).
  - With the window behind, the row is gray and both look as at rest.
- 2026-12-30T06:49Z Design round on kit/t2740-selected-icons (branch only, no checks, shipped look unchanged): entry 'Icons on selected rows', Today plus A own colors, B darker folder, C flat one color, D plate behind. A to C drop the file edge and the thumbnail hairline on accent rows. Iteration text waits for the coordinator; not posted.
- 2026-12-30T06:54Z The coordinator looked at the options in yellow and blue, light and dark: right. The question goes to the owner in this task's thread.
- 2026-12-30T06:56Z Iteration 1 posted (branch at 08bd731ce3). B checked in all six accents, light and dark: the folder stands out; its sign, weak before, is now pale. No canvas change of main's was missing. The entry builds from the pushed branch with the preview's folders (off screen; no window opened).
- 2026-12-30T06:56Z blocked: waiting for the owner's choice among A to D (in the thread)
- 2026-12-31T06:59Z no answer needed: this is the same as in T1128, where newer drawings of folders and files on a selected row are up. It is asked there only; the four ways here stay as a reference
- 2026-12-31T06:59Z Folded into T1128: the owner's remark is the same, and was given again there on 2026-12-31 on newer drawings. To close with T1128.
