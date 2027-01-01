---
id: T3018
title: Desktop: a person sees that a file dialog waits behind
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T09:10Z
parent: T3005
---

## Goal

A program that is not in front asks for a file dialog. The dialog opens behind and does not take the keyboard, which is right (T3005). But nothing on the screen says that it is there: the compositor marks it as waiting, and neither the dock nor the menu bar shows the mark.

Two ways, for a design round with the owner:

- A mark in the dock. The dock reads the list of waiting windows, which the compositor sends already. The mark would be on Files' icon, since Files draws the dialog, and a press brings the dialog.
- A quiet banner: a program asks for a file, with a button that brings the dialog. It can name the program where that is known. It needs more to be passed from the compositor to the desktop.

No round is begun while the owner's inbox is as full as it is.

## Done when

- [ ] The owner has chosen how it is shown
- [ ] A person sees that a dialog waits, also under a large window, and a press brings it
