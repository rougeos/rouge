---
id: T902
title: Shell surfaces: a field that asks for the focus gets it at the first frame
status: done
owner: t616-emoji-picker
area: kit
created: 2026-12-23
updated: 2026-12-23T15:57Z
---

## Goal

A field that asks for the focus does not get it in a surface of the desktop that is there from the program's first frame. One that is shown later gets it. T353 repaired the same for windows.

Found in T876's trials. The lock screen and the launcher are surfaces of this kind.

## Done when

- [ ] The cause is written down, with what T353 changed for windows
- [ ] A field that asks for the focus has it in a surface shown at the program's first frame, checked in a real session
- [ ] The check fails without the change

## Log

- 2026-12-23T15:57Z done

## Result

Withdrawn on the day it was filed. A surface of the desktop that takes the keyboard does focus its field at the first frame, read in the code by the agent that reported it. The trial's surface was one that never takes the keyboard, and no piece of the desktop is that.
