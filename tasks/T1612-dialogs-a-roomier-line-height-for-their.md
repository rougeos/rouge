---
id: T1612
title: Dialogs: a roomier line height for their text, side by side
status: in-progress
owner: t1611-title-gap
area: kit
created: 2026-12-26
updated: 2026-12-26T11:45Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T771
preview: canvas kit/t1612-dialog-lines: Dialog: line height (compare)
---

## Goal

The owner, 2026-12-26, in the thread of T771 (deleting an app in Files):

"Warning is clear! Line height in dialogs is a little tight. Have another agent take a look and show me options."

A design round on the text of dialogs: the line height of the description, and with it the space between the title, the description and the buttons.

It is about the library's dialog, so every app's dialogs follow. The look is chosen before anything is checked or landed.

## Choice

Dialog text: which line height?

1. 20
2. 19
3. 21
4. keep 17

Lean: 1

## Thread

- 2026-12-26T11:45Z agent, iteration 1: The dialog text sits on a line of 17. Side by side on a window: 17 (today), 19, 20 and 21, with the space under the title and above the buttons growing with it; a one-line dialog, the app data warning, a list of choices and a long one that scrolls. The buttons at the top show one column alone, to flip between them.
  - Only the description's line grows; the buttons and choices stay as they are.
  - Note: the Files preview you saw the warning in is on older code, so compare with the 17 here.
  - I would take 20: the warning gets room to breathe and the lines still read as one paragraph.
  - your turn: which one?

## Done when

- [ ] The owner has compared line heights in short and long dialogs through Open Preview and has chosen
- [ ] The choice is in the library's dialog with its checks and the design note, and Apps is told

## Log

- 2026-12-26T11:13Z assigned: t1611-title-gap
- 2026-12-26T11:18Z started
- 2026-12-26T11:19Z Compare entry built (kit/t1612-dialog-lines): description line 17/19/20/21 with the gaps following, in four dialogs on a window, light and dark. The default is unchanged. Sent to the coordinator to look at.
- 2026-12-26T11:45Z preview: canvas kit/t1612-dialog-lines: Dialog: line height (compare)
- 2026-12-26T11:45Z asked: Dialog text: which line height? (1: 20; 2: 19; 3: 21; 4: keep 17)
- 2026-12-26T11:45Z Preview set, iteration 1 posted and the question asked.
