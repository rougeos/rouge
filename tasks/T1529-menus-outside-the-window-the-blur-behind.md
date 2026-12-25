---
id: T1529
title: Menus outside the window: the blur behind them
status: in-progress
owner: t1529-menu-blur
area: kit
created: 2026-12-25
updated: 2026-12-25T07:52Z
parent: T535
---

## Goal

A menu can be drawn in a surface of its own and leave its window, as on macOS (T535). It is built behind a switch that is off.

In such a surface the menu paints an opaque background today, because it has nothing of its window under it to blur. Our compositor can blur what is behind a window's menu since T530, and checks that it does. The framework does not ask it to.

This task is the framework's half: the menu's rectangle and corners are told to the compositor before its first frame, and the menu paints its translucent form when the compositor says that it draws the blur.

Not in it: a menu out of the menu bar (the compositor keeps that request and does not draw it yet), macOS, and turning the switch on.

## Done when

- [ ] A menu, a select's list, a context menu and a submenu that leave their window show the desktop's blur behind them on our compositor, from their first frame
- [ ] Where the compositor does not draw it (switched off, another compositor, a menu out of the menu bar), the menu keeps the opaque form, and changes when the answer changes while it is open
- [ ] A closing menu keeps its look until it is gone, and nothing is told of a surface that has gone
- [ ] Each new check seen to fail with its fault put back; the whole framework run and the desktop's read
- [ ] The price from the press to the first frame, with and without the blur, measured the same way as in kit/docs/overlays.md

## Log

- 2026-12-25T07:51Z assigned: t1529-menu-blur
- 2026-12-25T07:51Z T1522's part is on main (f30cfed2e), so the work can start. A new agent on Sonnet 5.6 takes it, on kit/t1529-menu-blur.
- 2026-12-25T07:52Z started
