---
id: T2623
title: Screen reader: a choice that grows is said, and a new folder has its own count
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:21Z
parent: T2602
---

## Goal

Apps tried Files of the 72nd build with Orca 50.3 (run 52538113108). The large icons are read now. Two things are not right:

1. Shift+Left chose a second item. Files and the accessibility bus both had the two items, and nothing was said.
2. In 5 of 6 entries into a folder of one or of five rows, the reader told the three rows of the folder before.

Both come from the framework's controls, so other apps have them too. The second may be the order of what we tell: the focus before the new number of items.

## Done when

- [ ] Shift and an arrow say what was added to or taken from the choice, and how many are chosen, in a list, a table and the large icons
- [ ] A folder that is entered is announced with its own number of items, in six of six entries, not with that of the one before
- [ ] Both are heard with Orca on a hosted machine, and a check of each is red without the change

## Log

- 2026-12-29T14:19Z started
- 2026-12-29T14:22Z Read Orca 50.3's source. A growing choice is silent because Orca keeps its place on an item still chosen; it says selected only after a Space it saw, and our compositor shows it no keys. A walk of three controls with a trace of Orca's events is running (hosted).
- 2026-12-29T14:40Z Point 1 is in (kit/t2621-reader-choice): table, list and large icons say what was added or taken away and how many are chosen. Heard with Orca 50.3 on arm64 (gh-52542328193). Point 2: lists and large icons counted right; the table said the old count in 5 of 6 entries. We send focus before the table's count signal, and Orca takes focus first in any order, so it is left to the base's repair in the reader (T2423). Nothing changed for it.
- 2026-12-29T15:21Z Orca 50.3 walks done on both processors, same words (arm64 gh-52542328193, before gh-52543739501; x86_64 gh-52547690920). Waiting for the x86_64 checks (gh-52547736261).
