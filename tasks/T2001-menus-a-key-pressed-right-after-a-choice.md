---
id: T2001
title: Menus: a key pressed right after a choice arrives, also for a menu in its own surface
status: queued
owner: t1592-press
area: kit
created: 2026-12-27
updated: 2026-12-27T10:15Z
parent: T1592
---

## Goal

A person opens a menu with the keyboard, chooses with Return and presses the next key at once. For a menu drawn in its window that key arrives after the choice. For a menu in a surface of its own it is lost.

Found by the menus' blink (T1592), and there without it too: it is so on main today.

## Done when

- [ ] In a menu with a surface of its own, a key pressed right after a choice by the keyboard arrives, as it does for a menu in the window
- [ ] The check of the menus' blink asks for it at once again, not after half a second

## Log

- 2026-12-27T09:52Z Goes together with T1592 now: with the blink the same loss happens after a choice by the pointer too, for as long as the finished menu is still drawn. Same agent.
- 2026-12-27T09:52Z assigned: t1592-press
- 2026-12-27T09:53Z Trial started: where a key goes right after a choice in a surface menu, with a Wayland trace, on the compositor with finish and on main's.
- 2026-12-27T10:15Z Trial gh-52092031103 (arm64, surface menu): two losses.
  - With the compositor that knows finish: a key sent after the keyboard is back on the window still goes to the finished menu in the renderer, until it is destroyed 0.1 s later. New with the blink.
  - On either compositor: a key sent in the same instant as Return goes to the menu's surface and is dropped. That is main today.
  - Way proposed to the coordinator before building.
