---
id: T1630
title: Sections: parts that are no rows, a row that acts, and a status that is read out
status: done
owner: t2330-app-icon
area: kit
created: 2026-12-26
updated: 2026-12-29T06:04Z
parent: T1589
---

## Goal

Three things the Settings design (T372) still builds for itself around the library's section (T1589):

- a part that is no row, such as a chart or the storage bar, does not know its place in the group;
- a row that does something at once, instead of opening a page, still shows the chevron;
- a status that changes in a row is not told to a screen reader.

## Done when

- [x] A part of a section that is no row (a chart, a storage bar) gets the section's edges and lines right in first, middle and last place
- [x] A row can act without opening a page: no chevron, read as a button
- [x] A status line that changes is told to a screen reader once

## Log

- 2026-12-29T02:51Z assigned: t2330-app-icon
- 2026-12-29T02:51Z started
- 2026-12-29T02:54Z Built on kit/t1630-sections (from joint-69): SectionPart, SectionRow's isAction and isStatus, canvas entries, checks. apps-coordinator's cases (#18007): the storage gauge and battery history as one part each; Check Again in Updates as a row that acts; the automatic updates switch's line, saving or refused, told once and quiet on repeats. Sound's messages are in the section's note, which this does not cover.
  - Hosted runs on both processors with planted faults: gh-52436671582, gh-52436686476.
- 2026-12-29T04:16Z checked: A part of a section that is no row (a chart, a storage bar) gets the section's edges and lines right in first, middle and last place
- 2026-12-29T04:16Z checked: A row can act without opening a page: no chevron, read as a button
- 2026-12-29T04:16Z checked: A status line that changes is told to a screen reader once
- 2026-12-29T04:16Z Handed in: kit/t1630-sections b8c1c9b5a5. Types ok (gh-52439746740); the section's part 30/0 and the corners' fault red on both processors (gh-52440442698, gh-52440463271); the other planted faults red (gh-52436767808, gh-52436778756). Not run on macOS; no screen reader but Linux's accessibility bus.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:04Z done

## Result

A section holds a chart, a row that acts, and a status that is read out once. On main in 74d797e860.
