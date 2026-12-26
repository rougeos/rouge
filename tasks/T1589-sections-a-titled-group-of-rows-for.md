---
id: T1589
title: Sections: a titled group of rows for settings and forms, in the library
status: in-progress
owner: t1589-sections
area: kit
created: 2026-12-26
updated: 2026-12-26T08:37Z
parent: T279
preview: canvas kit/t1589-sections: Components/Section/Section; Components/Section/Section: rows that open; Components/Section/Section: long content; Components/Section/Section: states and odd cases
---

## Goal

The owner, 2026-12-26, on the Storage page (T802): "This whole \"settings section\" component with header, rows, subtext needs to become part of the base component library, as I'm sure apps could benefit from using it."

The look exists twice today, once in the Settings prototype (T372) and once in the Storage page (T802), each with its own files. One of them goes into the library and both use it.

It is the first piece of T279's forms, and what an app's own settings panel will be made of. The spacing question of T454 stays open: the values are those the owner saw.

## Done when

- [ ] A section with a title, rows on a rounded panel and a note under it, in the component library, with the look the owner saw on T802
- [ ] Its row: a label with a line under it, an icon, a value or a control at the end; a row that opens something, and a Show All row, are pressed as a whole
- [ ] Keyboard, focus ring and a screen reader's reading of the section and of each kind of row, each with a check seen to fail
- [ ] Canvas entries, docs and an entry in kit/docs/changes.md; pictures looked at by the coordinator, light and dark
- [ ] The Settings design's groups drawn with it in a trial, each difference from today's picture listed; the Settings design (T372) and the apps coordinator are told

## Log

- 2026-12-26T08:10Z started
- 2026-12-26T08:10Z assigned: t1589-sections
- 2026-12-26T08:11Z Plan sent to the coordinator; no code before the answer.
  - Found: main holds no Settings prototype, it is on kit/t372-settings-design with a design round open.
- 2026-12-26T08:12Z reworded item 5 of 'Done when'; it was: The Settings prototype draws its groups with it, with the same picture as before; the apps coordinator is told
- 2026-12-26T08:17Z Built: Section, SectionRow, SectionRows, canvas entries, docs and a behaviour part; 190 unit tests pass on the Mac (head 7f64429611).
  - A hosted job (gh-51920705838) runs types, the part clean and with 8 faults, pictures and the T372 trial.
- 2026-12-26T08:25Z First hosted job (gh-51920705838): types clean, 190 tests, lines and corner lines pass; the part broke off at the AT-SPI read, because assistive technology was not switched on (my check's fault).
  - The corner reading was also too weak (the panel shows through a rounded row). Both repaired; second job gh-51921584904 is running.
- 2026-12-26T08:37Z preview: canvas kit/t1589-sections: Components/Section/Section; Components/Section/Section: rows that open; Components/Section/Section: long content; Components/Section/Section: states and odd cases
- 2026-12-26T08:37Z Hosted jobs gh-51921584904 and gh-51922448634 at 271f3742f9: types clean, 190 tests, the part 17 PASS, 0 failed. Each check seen red with its fault (11 faults).
  - T372 trial: 6 of 64 pictures the same, the rest differ by row heights.
  - Started the kit run on the branch; the preview is set to the four canvas entries.
