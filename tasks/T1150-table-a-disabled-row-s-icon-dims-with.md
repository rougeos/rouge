---
id: T1150
title: Table: a disabled row's icon dims with its text
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-24
updated: 2026-12-24T05:05Z
parent: T1141
---

## Goal

A disabled row of a table has dimmed text, but its icon keeps its tint: a locked folder in the accent looks as if it could be opened.

A list dims the icon with the title since T1141. The table follows.

The kit coordinator, 2026-12-24: "A disabled table row's icon should dim with its text, yes: please open that as a small task of your own and do it, with a picture before and after".

## Done when

- [x] A disabled row's icon has its text's ink, whatever its tone, in both appearances, and a check fails without it
- [x] Every other row looks as before; a picture before and after

## Log

- 2026-12-24T01:25Z started
- 2026-12-24T01:26Z In 185038907 on kit/t1089-last, from 7151846ae: a disabled row's icon takes the row's ink, whatever its tone. The canvas entry (Table: filled icons) has a disabled folder for it, and row-icon-ink.mjs reads one in a table and in a list.
  - The plain tests: 170 pass, with a new case on the records. No type error.
  - Pictures before and after, and the check against the old code: gh-51482393118.
- 2026-12-24T01:35Z Proven (gh-51482393118, Linux, both scales): with the change the ink check passes, 78 a scale. Without it 4 fail a scale: the disabled row's icon in the accent, and in the secondary ink, in light and dark.
  - Of the 16 entries with tables or lists only Table: filled icons differs, and there only in the place of its disabled rows' icons. Looked at in light.
- 2026-12-24T01:35Z checked: A disabled row's icon has its text's ink, whatever its tone, in both appearances, and a check fails without it
- 2026-12-24T01:35Z checked: Every other row looks as before; a picture before and after
- 2026-12-24T01:48Z main and tables in a real window with the change: 188 pass, 0 fail (gh-51483780827).
- 2026-12-24T01:48Z blocked: finished, waits for the landing (185038907 on kit/t1089-last)
- 2026-12-24T01:48Z A correction: 15 entries were drawn, not 16. One differs, and the other 14 are the same byte for byte.
- 2026-12-24T01:53Z Read by the coordinator, goes into the seventh tree (#9065).
- 2026-12-24T05:05Z done

## Result

On main in 82d041977; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
