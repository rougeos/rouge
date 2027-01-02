---
id: T3227
title: Menus: one that arrives late stays open unseen, and the next press only closes it
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T10:38Z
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

## Log

- 2027-01-02T10:38Z From the base system's rounds on a real image (48, desktop 98) under heavy load: in 3 of 22 rounds the menu took 1.0 to 1.5 seconds to come, and Return then opened nothing; the two misses of the key came right after such a round. This is what this task describes. Without load: 24 of 24 right.
  - Desktop 99 (T3192) takes away the usual reason for a late menu. What is left is counted again on an image that has it.
  - A late menu should also take the Return that was meant for it, or open nothing and be gone.
