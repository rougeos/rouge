---
id: T1529
title: Menus outside the window: the blur behind them
status: in-progress
owner: t1529-menu-blur
area: kit
created: 2026-12-25
updated: 2026-12-25T08:47Z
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
- 2026-12-25T07:54Z Plan sent to kit-coordinator: material.rs keeps a popup's material object by window and overlay node; told after open and from the popup content's layout; no compositor change expected (the exit picture reads the committed state, which our destroy does not touch).
- 2026-12-25T07:56Z The agent's plan is read and accepted by the coordinator. To hold by a check as well: a size reported after the menu has closed must not be told to the compositor, since that would be a protocol error, which ends the app.
- 2026-12-25T08:33Z Code and check are on kit/t1529-menu-blur.
  - First clean hosted run of the new check still had reds of the check's own (submenu never opened by pointer, a count) and readings to explain; a diagnostic run is going.
- 2026-12-25T08:43Z Diagnosis: a popup's content fades in from nothing (the renderer's popup runtime has presence opt-in off, unlike a window's), while the compositor draws its blur at full at once.
  - A trial run with that one line changed on the job's machine only is going, to prove it.
- 2026-12-25T08:44Z Found by the agent in the first pictures, confirmed by the coordinator in the renderer's source: a menu in a surface of its own fades its content in, while the blur behind it is whole at once. The renderer makes such a surface with settings of its own, not the window's.
  - Three settings of our windows are lost there: elements appear at once, a flick glides on after the lift, and our own smoothing of text. The first is seen; the other two are read in the source and still to be tried.
  - It is on main too, but only behind the switch that is off by default (T535), so nobody has it.
  - Decided: a small patch to the renderer, which hands the window's settings on, and a check for each.
- 2026-12-25T08:47Z The renderer's patch (kit/patches/rune/proposed/popup-runtime-settings.patch, ae67fadb3) is read by the coordinator: it reaches all five places that make a menu's content, changes nothing for anyone who gives no settings, and applies to the pin. It goes on the fork once the checks say which of the three settings show.
