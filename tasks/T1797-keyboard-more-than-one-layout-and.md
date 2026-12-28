---
id: T1797
title: Keyboard: more than one layout, and shortcuts where a layout has no Latin letters
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T22:41Z
---

## Goal

The keyboard types with the first layout that was chosen (T1774), and only with that one. Who writes Russian or Greek needs two: one of them for passwords, addresses and names of files.

With such a layout alone, a shortcut that names a Latin letter finds none. Control-Command-Q does not lock then; read in the code on 2026-12-26, not tried.

## Done when

- [ ] A person can have several layouts and change between them by a key and in the menu bar, which shows the one in force; the locked screen and the sign-in screen offer it too
- [ ] With a layout without Latin letters, the desktop's own shortcuts and those of our apps work by the key's place, Control-Command-Q included
- [ ] Seen with a Russian and a Greek layout under our compositor

## Log

- 2026-12-26T22:41Z From Apps (T1820): before a password is typed in the first-start setup, the program wants to know which layout its keys really come through, and not only which one the locale service names. The framework can tell it from the keymap that the window was given. It is part of this task: the menu bar needs the same.
