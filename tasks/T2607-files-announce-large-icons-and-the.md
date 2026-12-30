---
id: T2607
title: Files — Announce Large Icons and the selected item as it changes
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T14:08Z
parent: T1105
---

## Goal

A person using a screen reader cannot tell which item they would open after switching from List to Large Icons.

In Files, select Study between Change and Readme.txt. Move focus to the View control. Press Left to reach Large Icons, then Space to choose it. Tab into the grid, then press Right.

On desktop 71 in hosted arm64 run 52513761448, Orca 50.3 said Large Icons was unselected before Space and then said nothing. On entering the grid it announced one row and three columns without naming Study. Right selected Readme.txt in Files and on AT-SPI, with no reader output.

Check the shared SegmentedControl and IconGrid with Kit’s T2602 review. Report any app responsibility to Apps.

## Done when

- [x] Reproduce the switch and selection on a minimal Kit example. Compare checked state, focus and selection events with the Orca transcript.
- [x] A keyboard user can hear which view was chosen, which file has focus on entry and which item is selected after an arrow. Keep the selection and keyboard behavior intact.

## Log

- 2026-12-29T11:51Z assigned: t2607-icons-spoken
- 2026-12-29T11:55Z Repair pushed on kit/t2607-icons-spoken (1ae43e294): the grid's keyboard item gets the reader's focus (activedescendant); on Linux a chosen segment is announced, since Orca drops a radio's new check unless it saw Space and our compositor shows it no keys. One hosted job each processor started (check, old components, Orca 50.3).
- 2026-12-29T12:21Z First runs gh-52515244193 (arm64) and gh-52515259454 (x86_64): old components red in the five new lines; Orca then read a whole line of icons with the focus on a cell. Trial gh-52518321873: as a list box Orca says names and '38 items'. Now: list box on Linux only, grid kept on macOS; checks rerun.
- 2026-12-29T13:01Z Checks on kit/t2607-icons-spoken: icon-grid part gh-52525023899 (arm64). main, icon-grid, segmented, assistive: 263 pass, only the one mended line failed, on gh-52522263061 and gh-52522274199; old components red. Orca 50.3 now says the selected item on entry and at each arrow, and the chosen segment on Space. Not heard with VoiceOver.
- 2026-12-29T13:03Z Read by the coordinator and joined to the 72nd build (kit/t2607-icons-spoken, 3e7bb83244).
  - With Orca on Linux: entering the large icons says the list, how many and the item's place; each arrow says the next name; choosing a segment says its label.
  - Lost on Linux: the row and the column; the place among all items is said instead. On macOS nothing changes.
  - When the reader gets the keys from the compositor (T2603), the segment's own announcement goes, or it is said twice.
  - Left: extending the selection with Shift and an arrow is silent; Files itself was not walked with Orca.
- 2026-12-29T13:03Z assigned: kit-coordinator
- 2026-12-29T13:38Z In the 72nd's framework run the check of a scrolled grid's menu looked for the grid's old role. It takes the new one on Linux now; the grid is as it was.
- 2026-12-29T14:08Z checked: Reproduce the switch and selection on a minimal Kit example. Compare checked state, focus and selection events with the Orca transcript.
- 2026-12-29T14:08Z checked: A keyboard user can hear which view was chosen, which file has focus on entry and which item is selected after an arrow. Keep the selection and keyboard behavior intact.
- 2026-12-29T14:08Z done

## Result

On main with the 72nd desktop build (5d1470103d). The large icons are read as a list of names, with the chosen one, and a switch of the view says what was chosen.
