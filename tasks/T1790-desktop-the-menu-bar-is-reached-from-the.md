---
id: T1790
title: Desktop: the menu bar is reached from the keyboard
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T21:06Z
---

## Goal

Whoever uses the keyboard alone, or a screen reader, cannot reach the menu bar today: not the system's menu, not the clock with the Control Center behind it, not the status items.

A menu opened by a key has its first item chosen since T1756. What is missing is the way into the bar.

On a Mac it is Control-F2 for the menus and Control-F8 for the status items. Which key it is here is a small question of its own, asked with a proposal, and it goes on the list of the system's keys.

## Done when

- [ ] A key brings the keyboard to the bar from any app, and Escape or the same key gives it back to the window that had it
- [ ] The arrows go along the bar and open its menus with their first item chosen; a screen reader hears each by its name
- [ ] No app can take that key, and it does nothing while the screen is locked
