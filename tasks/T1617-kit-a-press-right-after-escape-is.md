---
id: T1617
title: Kit: a press right after Escape is sometimes swallowed beside a menu in its own surface
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T17:24Z
---

## Goal

A press made right after Escape closes a menu in a surface of its own is sometimes swallowed when the app is slow to answer: in 7 to 8 of 100 tries of slow-press.surface-escape.

It fails safe: nothing is pressed that should not be. Only a window's menu in a surface of its own has it, which is off by default.

Likely the popup's Escape and the window's press being read from two queues, the press judged first. Not proven: 100 traced tries (gh-51939705589, with the Wayland log on) all had the Escape first and all passed. Until then the case prints KNOWN in test/slow_press.py.

## Done when

- [ ] A trace of a swallowed press shows the cause
- [ ] slow-press.surface-escape passes 100 of 100 and the KNOWN is gone

## Log

- 2026-12-26T17:24Z Both cases a hundred times on x86_64 with nothing else on the machine (gh-51980485408): after Escape 100 of 100, after choosing an item 100 of 100. So a lost press needs a busy machine.
  - A run of the apps' branch lost one of five after choosing an item (run 51974696766, x86_64), the neighbour of the case known here. Same shape: the menu closes and the press goes with it, nothing is pressed that should not be.
  - The next trial runs both cases beside a load, as the parts of a run have it.
