---
id: T1428
title: Files — What stays selected if a different item takes the same name?
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T12:24Z
parent: T776
---

## Goal

In a window that stays open, Files can highlight an unrelated item after a folder refresh. D517 already clears that highlight when reopening a saved window. A normal save in some editors replaces a file too.

## Choice

You select Report.pdf. While the window stays open, an editor or another window replaces it with a different file named Report.pdf. Should the new file stay selected?

I suggest keeping the highlight only if Files can tell it is the same item. This keeps ordinary edits selected and matches reopening a saved window. Editors that save by replacing a file would lose the highlight.

1. Keep the highlight only for the same item. Clear it if unsure.
2. Keep the highlight for the same name and kind while the window stays open.
3. Keep the highlight for the same name, even if the kind changes.

Lean: 1

## Answer

- 2026-12-26T11:57Z option 2: Keep the highlight for the same name and kind while the window stays open.

## Done when

- [x] Record how an open window handles a replacement, an in-place edit and cases where Files cannot identify the item.

## Log

- 2026-12-24T11:58Z started
- 2026-12-24T11:58Z asked: You select Report.pdf. While the window stays open, an editor or another window replaces it with a different file named Report.pdf. Should the new file stay selected?\n\nI suggest keeping the highlight only if Files can tell it is the same item. This keeps ordinary edits selected and matches reopening a saved window. Editors that save by replacing a file would lose the highlight. (1: Keep the highlight only for the same item. Clear it if unsure.; 2: Keep the highlight for the same name and kind while the window stays open.; 3: Keep the highlight for the same name, even if the kind changes.)
- 2026-12-24T11:58Z reworded: You select Report.pdf. While the window stays open, an editor or another window replaces it with a different file named Report.pdf. Should the new file stay selected? I suggest keeping the highlight only if Files can tell it is the same item. This keeps ordinary edits selected and matches reopening a saved window. Editors that save by replacing a file would lose the highlight. (1: Keep the highlight only for the same item. Clear it if unsure.; 2: Keep the highlight for the same name and kind while the window stays open.; 3: Keep the highlight for the same name, even if the kind changes.)
- 2026-12-26T11:57Z answered: option 2 (Keep the highlight for the same name and kind while the window stays open.)
- 2026-12-26T12:23Z D531 covers live changes. Keep the same name and kind highlighted after an edit or replacement. Drop missing entries and unconfirmed kinds. The first open after a refresh checks its target separately.
- 2026-12-26T12:23Z checked: Record how an open window handles a replacement, an in-place edit and cases where Files cannot identify the item.
- 2026-12-26T12:24Z done

## Result

D531 in fe11280ab keeps a matching name and kind highlighted within the same window. T1052 carries the implementation checks. D517 still covers reopening.
