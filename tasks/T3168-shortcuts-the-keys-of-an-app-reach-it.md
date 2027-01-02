---
id: T3168
title: Shortcuts: the keys of an app reach it from a web page and a terminal, and Command-period cancels
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T02:19Z
parent: T3165
---

## Goal

The pass over the shortcuts of our apps (T3165, the owner, 2027-01-01) found three things that only the library can do.

- In a web view the page takes all keys but Quit, so Cosmos' own keys do not work while the page has the keyboard.
- In a terminal only W, Q, T and N reach the window with Control-Shift, so most of Terminal's new keys have none for a person whose shortcut key is Control.
- Command-period is Cancel in a dialog on a Mac, and does nothing here.

None of them holds Desktop 97 back. A page or a program in a terminal keeps every key that the app has not bound.

## Done when

- [ ] A web view lets Close, Back, Forward and Reload out of a page that has the keyboard, as it lets Quit out, where the app has bound them
- [ ] TerminalView lets through each Control-Shift key that the app has bound, and no other
- [ ] Command-period cancels a dialog, as Escape does
- [ ] A check for each, with Command and with Control as the shortcut key

## Log

- 2027-01-02T01:01Z To add, from Apps: one list of the keys that the compositor takes before any app, which the commands' test holds every app's table against. Show Sidebar had been given Option-Command-S, the screen reader's switch, and only a check in a running menu bar found it
- 2027-01-02T02:19Z The web view's point is done in T2859, which is at the start of Desktop 98
