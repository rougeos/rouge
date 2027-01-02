---
id: T3191
title: System menu: Control-Escape twice opened nothing a screen reader could find, right after an app opened
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T05:04Z
---

## Goal

The system menu opens each time its key is pressed, also in the first seconds after an app has opened.

Seen once by the base system's test of the menu (G43, x86_64, image 45 with desktop 95, on a runner 1.6 times slower than usual):

- By the keys, Settings was opened from the menu and had the keyboard after 0.9 seconds
- Control-Escape then gave no menu that a screen reader could find, twice, with 8 seconds of waiting each
- Settings had the keyboard the whole time
- A few seconds later in the same session the same key opened it each time
- With the pointer everything passed, and the same test had passed before with the same desktop

Not known: whether the press was lost, or the menu was drawn and not told to the screen reader, or the first press opened it unseen and the second closed it.

## Done when

- [ ] The cause is known and shown by a check that fails without the repair
- [ ] Repaired, with the check green on both processors and repeated under load
