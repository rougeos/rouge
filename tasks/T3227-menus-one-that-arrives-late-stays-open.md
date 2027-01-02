---
id: T3227
title: Menus: one that arrives late stays open unseen, and the next press only closes it
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T09:38Z
---

## Goal

Found while repairing the first menu after a start (T3192).

The system menu's key waits a quarter of a second for the menu. On a very busy computer the menu can come later than that. It then asks for its place without the keyboard, and the compositor has nothing to refuse. Nobody sees the menu, but the menu bar takes it for open.

What a person meets: the key does nothing, and the next press does nothing either, since it only closes the menu that was never seen. Escape goes to the app in front.

The base system's test met two dead presses in a row that fit this, on the image with desktop 98. That run keeps no log that proves it.

T3192 makes late menus rarer. This task makes a late one harmless.

## Done when

- [ ] A menu that could not take the keyboard or is not on the screen counts as closed, so the next press opens it
- [ ] A check opens one late on purpose, and fails without the repair
- [ ] The system menu's key, the other menus of the bar, and the dock's menus are tried the same way
