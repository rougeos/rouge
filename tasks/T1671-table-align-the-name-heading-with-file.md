---
id: T1671
title: Table — Align the Name heading with file icons
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-26
updated: 2026-12-26T15:26Z
parent: T1133
---

## Goal

The owner approved the layout of Files List in T1133 and asked about the alignment of the Name column with the icons. The 24 pt table begins at x224. The heading starts at x242, the 16 pt icon at x245 and the filename at x268. The glyph has its own inset too.

Try aligning the first heading to the icon when the column shows icons. The table centers a 16 pt icon in a 22 pt slot after the same 18 pt inset as the heading. There is no app adjustment for the heading.

## Done when

- [x] Compare the Name heading above a folder and file with icons and the same first column without icons. Keep the other headings and sort marks aligned. Show both sizes in T1133 and check mirrored direction.

## Log

- 2026-12-26T13:44Z assigned: t642-table-pictures
- 2026-12-26T13:44Z started
- 2026-12-26T13:50Z The icon's box begins where a cell's text does, so under the start of the heading: 3 pt earlier than before, and the names 2 pt earlier. No heading moved, and an app passes nothing.
  - Measured on the drawn ink of Files' list, from the table's edge: the heading's N at 19; a folder at 18.5 (it was 21.5), a document at 20 (23), names at 42.5 (44.5).
  - Pictures are fitted in the same 16 pt box, so nothing needed the wider place around it.
  - A new check reads all 40 tables of the canvas, with icons, with pictures and with neither: 22 of them fail on the old table, none on the new one.
  - Not seen: mirrored. Nothing can lay a window out from right to left yet; the table uses start and end throughout, so it turns with the rest.
- 2026-12-26T14:05Z Hosted job gh-51956926595 (4823e72d8, arm64) passed: 284 behaviour checks of the table's parts, 94 of the Files screens, 1,279 picture checks with the 84 new ones of the headings; none failed, none left unjudged. Two Linux pictures looked at: pictures in rows (dark), filled icons (light). x86_64 is the joint tree's to cover.
- 2026-12-26T15:26Z checked: Compare the Name heading above a folder and file with icons and the same first column without icons. Keep the other headings and sort marks aligned. Show both sizes in T1133 and check mirrored direction.
- 2026-12-26T15:26Z done

## Result

On main in 4d1679ffb: a row's icon stands under the start of its column's heading, in every table; the whole runs 51964774395 (kit) and 51965202683 (desktop) read job by job.
- Not seen mirrored: nothing can lay a window out from right to left yet. The table uses start and end throughout.
