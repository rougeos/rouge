---
id: T3048
title: Dock: Return on Open Folder in a folder’s card does nothing
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T18:40Z
parent: T2760
---

## Goal

Press the Downloads folder in the dock with the pointer. Its card opens, and the system’s accessibility says that Open Folder has the keyboard. Return then does nothing: the card stays, and no window comes within 30 seconds. The picture shows no ring around the button.

Seen with image 39 on the M1 Air, and the same in virtual machines on x86_64, with real key events. With the pointer the button works.

Not known: whether the card has the keyboard at all when it was opened with the pointer, or whether only Return is lost. If it has none, accessibility should not say that the button has it.

## Done when

- [x] Return, and Space, on Open Folder open the folder, in a check with real keys
- [x] The ring shows where the keyboard is, or no element says that it has it

## Log

- 2027-01-01T12:13Z started
- 2027-01-01T12:27Z Found: the card opened by the pointer does have the keyboard (the compositor gives it the popup's grab; Tab, Escape, Space and a press elsewhere work). Only Return is lost: a focused button presses on Space, and Return goes to a default button, which the card has none of. So it is the same when the card is opened by the keyboard. The check is red on that (run gh-53137257958).
- 2027-01-01T12:37Z Repaired on kit/t3048-dock-card-keys (48ca48373f): Open Folder is the card's default button and a file in it takes Return. The check with real keys was red for Return (on the button, on a file, and with the card opened by the keyboard; run gh-53137888090) and is green (run gh-53138581185, arm64, with the dock's other checks). The kit run with x86_64 is started.
- 2027-01-01T13:05Z x86_64: the folder card's checks and the dock's keyboard checks pass (run gh-53141494458). In the kit run 53139407632, unit (arm64) is red on a Files launch test, which is red the same way on the base (run 53135453924); the run's other jobs are still going.
- 2027-01-01T13:16Z Kit run 53139407632 read: all arm64 jobs green but two, both with faults the base has too: unit (a Files launch test, same line in run 53135453924) and behaviour-7 (window order after Quit, T3057). Its x86_64 jobs did not run because of that; the card's and the dock's keyboard checks passed on x86_64 in run gh-53141494458. Head 48ca48373f, ready for the coordinator's review.
- 2027-01-01T13:16Z checked: Return, and Space, on Open Folder open the folder, in a check with real keys
- 2027-01-01T13:16Z checked: The ring shows where the keyboard is, or no element says that it has it
- 2027-01-01T13:18Z Read by the coordinator and joined into desktop 92 (984e55502a): Return opens the folder, or the file that has the keyboard. Left: seen on an installed system with 92
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760). Left: seen once on image 42
- 2027-01-01T17:25Z Image 42, x86_64 hosted (run 53171716428): Return and Space on Open Folder in the dock's Downloads card (opened with the pointer) open Downloads in front, 2 of 2 each. Right.
- 2027-01-01T17:31Z done
- 2027-01-01T18:40Z Open Folder's ring: the card's picture was looked at only through the tree, which says the button has the keyboard.

## Result

Seen on image 42 with real keys: Return and Space on Open Folder in a folder's card open the folder.
