---
id: T3048
title: Dock: Return on Open Folder in a folder’s card does nothing
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T12:13Z
parent: T2760
---

## Goal

Press the Downloads folder in the dock with the pointer. Its card opens, and the system’s accessibility says that Open Folder has the keyboard. Return then does nothing: the card stays, and no window comes within 30 seconds. The picture shows no ring around the button.

Seen with image 39 on the M1 Air, and the same in virtual machines on x86_64, with real key events. With the pointer the button works.

Not known: whether the card has the keyboard at all when it was opened with the pointer, or whether only Return is lost. If it has none, accessibility should not say that the button has it.

## Done when

- [ ] Return, and Space, on Open Folder open the folder, in a check with real keys
- [ ] The ring shows where the keyboard is, or no element says that it has it

## Log

- 2027-01-01T12:13Z started
