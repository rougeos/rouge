---
id: T2623
title: Screen reader: a choice that grows is said, and a new folder has its own count
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T18:56Z
parent: T2602
---

## Goal

Apps tried Files of the 72nd build with Orca 50.3 (run 52538113108). The large icons are read now. Two things are not right:

1. Shift+Left chose a second item. Files and the accessibility bus both had the two items, and nothing was said.
2. In 5 of 6 entries into a folder of one or of five rows, the reader told the three rows of the folder before.

Both come from the framework's controls, so other apps have them too. The second may be the order of what we tell: the focus before the new number of items.

## Done when

- [x] Shift and an arrow say what was added to or taken from the choice, and how many are chosen, in a list, a table and the large icons
- [ ] A folder that is entered is announced with its own number of items, in six of six entries, not with that of the one before
- [ ] Both are heard with Orca on a hosted machine, and a check of each is red without the change

## Log

- 2026-12-29T14:19Z started
- 2026-12-29T14:22Z Read Orca 50.3's source. A growing choice is silent because Orca keeps its place on an item still chosen; it says selected only after a Space it saw, and our compositor shows it no keys. A walk of three controls with a trace of Orca's events is running (hosted).
- 2026-12-29T14:40Z Point 1 is in (kit/t2621-reader-choice): table, list and large icons say what was added or taken away and how many are chosen. Heard with Orca 50.3 on arm64 (gh-52542328193). Point 2: lists and large icons counted right; the table said the old count in 5 of 6 entries. We send focus before the table's count signal, and Orca takes focus first in any order, so it is left to the base's repair in the reader (T2423). Nothing changed for it.
- 2026-12-29T15:21Z Orca 50.3 walks done on both processors, same words (arm64 gh-52542328193, before gh-52543739501; x86_64 gh-52547690920). Waiting for the x86_64 checks (gh-52547736261).
- 2026-12-29T15:43Z Ready for the coordinator: kit/t2621-reader-choice, with joint-73 merged. Checks: x86_64 gh-52547736261 (372 passed, 0 failed) and, after the merge, arm64 gh-52551839104 (375 passed, 0 failed; 290 package tests; types and translations clean). Without the change the three assistive.choice checks and one unit test are red. VoiceOver not heard. When the reader gets the keys (T2603), Orca's own words for Select All may double ours. Large icons say nothing on entering a folder until the first arrow, as before this change.
- 2026-12-29T15:46Z checked: Shift and an arrow say what was added to or taken from the choice, and how many are chosen, in a list, a table and the large icons
- 2026-12-29T15:46Z Point 1 is read and in the seventy-fourth's joint branch (098ed30462). The coordinator made one repair: a long choice is compared in one pass, where it took the square of its length.
  - Point 2, a table's count from the folder before, is the reader's own order of work and goes with the base's repair of the reader (T2423).
- 2026-12-29T18:47Z On main (6e252fc20d): a choice that grows or shrinks is said. Left: the count of a folder that is entered.
- 2026-12-29T18:56Z Heard in the real Files app on the 74th build, arm64, by Apps (job 52590040513): Shift with an arrow gives one sentence, "Study added, 2 chosen".
  - The count of a folder that is entered is still the one of the folder before, in six of six visits: the reader there does not have the base's repair (T2423). It is heard again on an image that has both.
