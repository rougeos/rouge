---
id: T2635
title: Screen reader: nothing is said twice once it gets the keys
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T18:47Z
parent: T2602
---

## Goal

With the two keys that turn the screen reader on (T2603), our compositor gives the reader the keys it asks for. Orca then says some things by itself that our controls say for it today.

Hear the controls with the real reader and its keys, and let each thing be said once.

## Done when

- [x] Orca 50.3 with the keys is heard at the segmented control, and at a table, a list and large icons: Space, arrows, Shift with an arrow, Command and a press, Select All
- [x] What our controls announce for the reader (T2607, T2623) stays only where the reader is silent
- [x] The checks over the bus say what is announced now

## Log

- 2026-12-29T15:48Z started
- 2026-12-29T15:48Z Temporary walk pushed on kit/t2635-said-once: our compositor, Orca 50.3 with its keys through it, segmented control, table, list and large icons, with and without our announcements. Hosted jobs on both processors starting.
- 2026-12-29T16:12Z Heard with the keys on both processors (gh-52556404065 arm64, gh-52556423266 x86_64), KeyEvent signals reach Orca 50.3.
  - Orca says a chosen segment itself (selected), at Space and at a pointer press: the control's announcement is removed.
  - In table, list and large icons Orca says nothing at Shift with an arrow, Command with a press or Select All: those announcements stay, none is doubled.
- 2026-12-29T16:33Z Done on kit/t2635-said-once (d27beb0ca4), not landed. SegmentedControl no longer announces; table, list and large icons keep their announcements.
  - Heard again after the change on both processors, same words (arm64 gh-52561007072, x86_64 gh-52561030969): assistive and segmented 44 pass, 0 fail; segmented.chosen a-pick and each-pick red with the announcement put back.
  - In those jobs one unit test failed, on the temporary app only; without it the package's 290 pass on the Mac. Types and translations clean. The temporary walk is out of the branch. VoiceOver not heard.
- 2026-12-29T16:33Z checked: Orca 50.3 with the keys is heard at the segmented control, and at a table, a list and large icons: Space, arrows, Shift with an arrow, Command and a press, Select All
- 2026-12-29T16:33Z checked: What our controls announce for the reader (T2607, T2623) stays only where the reader is silent
- 2026-12-29T16:33Z checked: The checks over the bus say what is announced now
- 2026-12-29T16:34Z Read by the coordinator and in the seventy-fourth's joint branch (d27beb0ca4).
  - Left for the next round of the audit (T2602): the first arrow in a table or a list chooses the row the reader already stands on, and nobody says so; and coming to a list with several rows chosen does not say how many.
- 2026-12-29T18:47Z done

## Result

On main with the desktop's 74th build (6e252fc20d).
