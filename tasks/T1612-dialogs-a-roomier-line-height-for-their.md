---
id: T1612
title: Dialogs: a roomier line height for their text, side by side
status: done
owner: t454-build
area: kit
created: 2026-12-26
updated: 2026-12-28T13:05Z
parent: T771
preview: canvas kit/t1612-dialog-lines: Dialog: line height (compare)
---

## Goal

The owner, 2026-12-26, in the thread of T771 (deleting an app in Files):

"Warning is clear! Line height in dialogs is a little tight. Have another agent take a look and show me options."

A design round on the text of dialogs: the line height of the description, and with it the space between the title, the description and the buttons.

It is about the library's dialog, so every app's dialogs follow. The look is chosen before anything is checked or landed.

## Choice

Dialog text, now at 13: which line height?

1. 20
2. 19
3. 18
4. 16, as 13 comes

Lean: 2

## Answer

- 2026-12-28T09:39Z option 2: 19

## Thread

- 2026-12-26T11:45Z agent, iteration 1: The dialog text sits on a line of 17. Side by side on a window: 17 (today), 19, 20 and 21, with the space under the title and above the buttons growing with it; a one-line dialog, the app data warning, a list of choices and a long one that scrolls. The buttons at the top show one column alone, to flip between them.
  - Only the description's line grows; the buttons and choices stay as they are.
  - Note: the Files preview you saw the warning in is on older code, so compare with the 17 here.
  - I would take 20: the warning gets room to breathe and the lines still read as one paragraph.
  - your turn: which one?
- 2026-12-27T02:48Z owner: What's the font size? Is it the standard 13 we've moved large controls to?
  - And from this preview, the Line 20 option works well.
- 2026-12-27T02:48Z agent: No, it is 14 here: this preview is drawn on main, where your 13 has not landed yet (it is being checked in T1601). The description goes to 13 with it, so I am putting 13 into this preview now, buttons and choices too, so you see your 20 at the real size. A few minutes.
- 2026-12-27T02:49Z agent, iteration 2: 13 is in the preview now: the description, the buttons and the choices. The columns are line 16 (what 13 gives by itself), 18, 19 and 20, with the gaps as before; 20 has the same 10 and 20 as the one you liked.
  - Look at the app data warning and the long one. At 13, a line of 20 is airier than 20 was at 14; 19 has the proportion you saw. I would take 19, and 20 is fine if you like the air. If the preview is open, close it and open it again.
  - your turn: 20 or 19?
- 2026-12-28T09:39Z owner: Go for 19.

## Done when

- [x] The owner has compared line heights in short and long dialogs through Open Preview and has chosen
- [x] The choice is in the library's dialog with its checks and the design note, and Apps is told

## Log

- 2026-12-26T11:13Z assigned: t1611-title-gap
- 2026-12-26T11:18Z started
- 2026-12-26T11:19Z Compare entry built (kit/t1612-dialog-lines): description line 17/19/20/21 with the gaps following, in four dialogs on a window, light and dark. The default is unchanged. Sent to the coordinator to look at.
- 2026-12-26T11:45Z preview: canvas kit/t1612-dialog-lines: Dialog: line height (compare)
- 2026-12-26T11:45Z asked: Dialog text: which line height? (1: 20; 2: 19; 3: 21; 4: keep 17)
- 2026-12-26T11:45Z Preview set, iteration 1 posted and the question asked.
- 2026-12-27T02:48Z answered: I asked a question.
- 2026-12-27T02:48Z The owner, 2026-12-27, in the thread:
  - "What's the font size? Is it the standard 13 we've moved large controls to?"
  - "And from this preview, the Line 20 option works well."
  - The preview drew 14 (main). T1601 settled 13 for large controls and the dialog's description, not yet on main: the preview gets 13 so that 20 is judged at the real size.
- 2026-12-27T02:48Z asked: Dialog text, now at 13: which line height? (1: 20; 2: 19; 3: 18; 4: 16, as 13 comes)
- 2026-12-27T02:48Z The preview now draws T1601's 13 pt, with lines 16, 18, 19 and 20 (commit on kit/t1612-dialog-lines). The owner liked 20 at 14 pt; asked to confirm it at 13, my lean 19 (the same proportion).
- 2026-12-28T09:39Z answered: option 2 (19)
- 2026-12-28T09:53Z The owner chose a line of 19 (09:39Z: "Go for 19."). It lands with the dialogs' spacing in T454, by the same agent, with its check and the design note.
- 2026-12-28T09:53Z assigned: t454-build
- 2026-12-28T10:45Z t454-build: taking it (the coordinator's assignment): 19 goes in with the dialogs' spacing on kit/t454-dialog.
- 2026-12-28T12:07Z Built with T454's dialog family on kit/t454-dialog (7fddfa5bf): description on a line of 19, 10 under the title, 12 above what follows. Whole run 52285454006 passed; handed to the coordinator to land.
- 2026-12-28T13:05Z done
- 2026-12-28T13:05Z checked: The owner has compared line heights in short and long dialogs through Open Preview and has chosen
- 2026-12-28T13:05Z checked: The choice is in the library's dialog with its checks and the design note, and Apps is told

## Result

On main with the 57th build (2c45c37ea), with T454's spacing. A dialog's text stands on a line of 19, as the owner chose. Apps is told.
