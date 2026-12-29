---
id: T2631
title: Sidebar — Keep disk status visible when the full badge does not fit
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T18:47Z
parent: T2031
---

## Goal

In the image 27 trial, Studio and Archive were two volumes of one drive. Each row showed only its name at the usual width. A person could not tell they eject together or whether it was safe to unplug.

Reproduce in Sidebar with two rows named Studio and Archive. Give each the same word badge “QEMU HARDDISK · Safe to unplug”. At 296 points both badges disappear. At 320 points both are visible. T1974 drops a word badge as a whole.

T2032 approved the grouping when volumes share a drive or names repeat. A fixed short badge loses that information even when there is room. Files cannot tell which text fits across translations.

Consider letting the app provide a shorter badge for the shared control to use when it fits and the full version does not. For unique volume names that might be “Safe to unplug”. Repeated names still need a distinguishing device label. Keep the full spoken label at both widths. Coordinate the visual choice with T1974.

## Done when

- [x] Review a shorter version for a word badge that cannot fit. Keep the full accessible name and the action inside the row.
- [x] Compare the default 296-point Files sidebar and the wider 320-point sidebar with Studio and Archive. Cover identical volume names and a translated status. Rows without a shorter version keep the T1974 behavior.
- [x] Tell Apps which shared control behavior or interface to use in Files.

## Log

- 2026-12-29T15:02Z Accepted by the coordinator: a row may give a shorter badge beside the whole one. The whole one is drawn where all of it fits, else the short one where that fits, else none (T1974). A reader is told the whole one each time. For the 74th build.
- 2026-12-29T15:02Z assigned: kit-coordinator
- 2026-12-29T15:04Z started
- 2026-12-29T15:04Z Built with layout alone, no measuring: shortBadge on the sidebar item, canvas rows, check, change note (commit 4d7873e9dc on kit/t2631-short-badge). Hosted job gh-52548139021 runs the check with and without the change and draws the entries.
- 2026-12-29T15:11Z gh-52548139021: sidebar-badge clean with the change; without it sidebar-badge.short.shorter alone is red. Pictures looked at, light and dark: differ from the old only in the rows with a shorter badge; other Sidebar entries are identical byte for byte. One structure test complained of a variant name; fixed (dba55328de). gh-52549430854 runs typecheck, tests, intl, the sidebar parts and the picture checks.
- 2026-12-29T15:35Z Head dba55328de. gh-52549430854: typecheck, component tests (288, 0 failed), intl check and the picture checks pass. gh-52552358964: the six sidebar behaviour parts pass, no FAIL or UNJUDGED. Not run: a full kit run, x86_64, macOS, a real screen reader. Ready for the coordinator; Apps takes up apps/files.
- 2026-12-29T15:35Z Read by the coordinator, pictures looked at, and taken for the seventy-fourth (dba55328de).
  - At 320 points two disks with the eject button still show the short badge: the button takes the room. That is right.
  - Not looked at: right-to-left text, and the badge on an accent-colored selection.
- 2026-12-29T15:35Z checked: Review a shorter version for a word badge that cannot fit. Keep the full accessible name and the action inside the row.
- 2026-12-29T15:36Z checked: Compare the default 296-point Files sidebar and the wider 320-point sidebar with Studio and Archive. Cover identical volume names and a translated status. Rows without a shorter version keep the T1974 behavior.
- 2026-12-29T15:36Z checked: Tell Apps which shared control behavior or interface to use in Files.
- 2026-12-29T18:47Z done

## Result

On main with the desktop's 74th build (6e252fc20d): `shortBadge` of a sidebar row.
