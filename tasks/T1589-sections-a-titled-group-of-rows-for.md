---
id: T1589
title: Sections: a titled group of rows for settings and forms, in the library
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T12:35Z
parent: T279
preview: canvas kit/t1589-sections: Components/Section/Section; Components/Section/Section: rows that open; Components/Section/Section: long content; Components/Section/Section: states and odd cases
---

## Goal

The owner, 2026-12-26, on the Storage page (T802): "This whole \"settings section\" component with header, rows, subtext needs to become part of the base component library, as I'm sure apps could benefit from using it."

The look exists twice today, once in the Settings prototype (T372) and once in the Storage page (T802), each with its own files. One of them goes into the library and both use it.

It is the first piece of T279's forms, and what an app's own settings panel will be made of. The spacing question of T454 stays open: the values are those the owner saw.

## Done when

- [x] A section with a title, rows on a rounded panel and a note under it, in the component library, with the look the owner saw on T802
- [x] Its row: a label with a line under it, an icon, a value or a control at the end; a row that opens something, and a Show All row, are pressed as a whole
- [x] Keyboard, focus ring and a screen reader's reading of the section and of each kind of row, each with a check seen to fail
- [x] Canvas entries, docs and an entry in kit/docs/changes.md; pictures looked at by the coordinator, light and dark
- [x] The Settings design's groups drawn with it in a trial, each difference from today's picture listed; the Settings design (T372) and the apps coordinator are told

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
- 2026-12-26T09:12Z The kit run's pictures job was red: rows' texts stood as siblings of other rows' controls. Each row's content and lines are now groups (3103ca2498).
  - gh-51925473215: all the workflow's picture checks pass, section part 0 failures, 190 tests. A second kit run is started.
- 2026-12-26T09:35Z checked: A section with a title, rows on a rounded panel and a note under it, in the component library, with the look the owner saw on T802
- 2026-12-26T09:35Z checked: Its row: a label with a line under it, an icon, a value or a control at the end; a row that opens something, and a Show All row, are pressed as a whole
- 2026-12-26T09:35Z checked: Keyboard, focus ring and a screen reader's reading of the section and of each kind of row, each with a check seen to fail
- 2026-12-26T09:35Z Finished and reported to the coordinator. Branch head 3103ca2498, kit run 51926588487 passed (section part 17 PASS, 0 failures). Waits for review and landing.
- 2026-12-26T09:36Z checked: Canvas entries, docs and an entry in kit/docs/changes.md; pictures looked at by the coordinator, light and dark
- 2026-12-26T09:36Z assigned: kit-coordinator
- 2026-12-26T09:36Z Accepted: pictures looked at in light and dark, code read, the whole run read (51926588487: none failed, every check main has and 17 new ones). It is in the next build's tree.
  - Left: x86_64 and the older macOS judge it in that build's run; T372 and the apps are told when it is on main.
- 2026-12-26T12:08Z On main as 0bebd1549 (2026-12-26). The apps' coordinator and the Settings design (T372) are told.
- 2026-12-26T12:08Z checked: The Settings design's groups drawn with it in a trial, each difference from today's picture listed; the Settings design (T372) and the apps coordinator are told
- 2026-12-26T12:35Z checked: The Settings design's groups drawn with it in a trial, each difference from today's picture listed; the Settings design (T372) and the apps coordinator are told
- 2026-12-26T12:35Z done

## Result

On main in 0bebd1549: `Section` and `SectionRow`, the titled group of rows of Settings' Storage page, are in the library, as the owner asked; main's runs 51943043124 (kit) and 51943045957 with 51945192492 (desktop) read job by job, and what was red in the kit run has its own tasks (T1633, T1640, T1641).
- How to use them is in kit/docs/changes.md. The Settings design (T372) and the apps are told.
- Its title and note move in line with the rows' text in the next build (the owner's remark on T372).
- What Settings still builds around it is T1630. Not tried with a real screen reader.
