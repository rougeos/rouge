---
id: T1141
title: List — Give individual rows a filled icon and a choice of tint
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-24
updated: 2026-12-24T05:05Z
parent: T1126
---

## Goal

Files shows a folder and a PDF in the first column of T775. Give a folder the accent tint and a PDF the secondary tint, and let the selected row choose the appropriate ink. T1128 supplies filled drawings at 16 points.

Table already accepts iconTone and isIconFilled. ListItem has an icon field and List draws Glyph with a fixed stroke. A sample of two items with different icons is enough to see what is missing.

## Done when

- [x] Draw the two kinds in a List with their requested fill and tint, retaining selection contrast in both appearances.
- [x] Existing line icons keep their current look by default. Supply an overlay for the T775 design round.

## Log

- 2026-12-24T00:48Z assigned: t642-table-pictures
- 2026-12-24T00:48Z started
- 2026-12-24T00:55Z The first cut: ListItem takes isIconFilled and iconTone, by the rule of Table's icons. One file, TypeScript only.
  - Drawn off screen on 87eb2f712 in light and dark, and looked at: each tone at rest, and on the fill, the accent and the tint. An item with neither keeps its outline in the title's ink.
  - The overlay for the Folder Views round went to t634-files-actions and apps-coordinator, for 87eb2f712 and for the older sample.
  - Next: the checks.
- 2026-12-24T01:00Z Committed: 6222142cd on kit/t1141-list-icons, from kit/joint-f0. The change, its canvas entry (List: filled icons), the checks and the entry in changes.md.
  - Existing lists look the same: 32 pictures of the 16 entries with a list or a table, drawn with and without the change, are identical byte for byte (macOS).
  - The check of the icons' ink holds the rule in both, 72 pass at each scale. Five faults put in on purpose each fail it.
  - Files has taken the overlay: Columns shows the folder tint and the secondary pages.
  - On Linux, all pictures and the parts with lists: gh-51478267927.
- 2026-12-24T01:07Z On Linux (gh-51478267927): the parts with lists pass (250, 0 fail). The pictures stopped at scale 1 on a true finding of the general check: the title of one row in the new entry, 0.92 pt off center.
  - The title is not off: its pixels are the same with the filled icon and with the outline. The check took the light corner beside the selection's curve for the row's first ink, and then the icon for text.
  - The table's rows are already measured clear of that corner. List rows now go the same way, and an exemption for the same cause in an older entry goes if every picture agrees.
  - Next: every entry's result before and after, then the job again.
- 2026-12-24T01:13Z The check's repair is a second commit, d11758fef. Over every component entry at both scales (macOS), 1158 rows measured: only the rows beside a selection's corner read otherwise, and they read as every other row now.
  - The old measure also hid a fault: in a row drawn by the test, a title 1 pt too low read as centered. The new case in row-centring.test.mjs fails with it.
  - The plain tests: 163 pass. All pictures on Linux: gh-51480289249.
- 2026-12-24T01:21Z checked: Draw the two kinds in a List with their requested fill and tint, retaining selection contrast in both appearances.
- 2026-12-24T01:21Z checked: Existing line icons keep their current look by default. Supply an overlay for the T775 design round.
- 2026-12-24T01:21Z All pictures on Linux (gh-51480289249, arm64, both scales): exit 0, 1122 pass, 0 fail, with 108 of the list's icon ink. Looked at the new entry there in light: as on macOS.
  - Ready for landing: kit/t1141-list-icons, d11758fef, two commits. Not run: x86_64.
- 2026-12-24T01:21Z blocked: finished, waits for the landing (kit/t1141-list-icons, d11758fef)
- 2026-12-24T05:05Z done

## Result

On main in ac4c8853f; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
