---
id: T1529
title: Menus outside the window: the blur behind them
status: done
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T10:44Z
parent: T535
---

## Goal

A menu can be drawn in a surface of its own and leave its window, as on macOS (T535). It is built behind a switch that is off.

In such a surface the menu paints an opaque background today, because it has nothing of its window under it to blur. Our compositor can blur what is behind a window's menu since T530, and checks that it does. The framework does not ask it to.

This task is the framework's half: the menu's rectangle and corners are told to the compositor before its first frame, and the menu paints its translucent form when the compositor says that it draws the blur.

Not in it: a menu out of the menu bar (the compositor keeps that request and does not draw it yet), macOS, and turning the switch on.

## Done when

- [x] A menu, a select's list, a context menu and a submenu that leave their window show the desktop's blur behind them on our compositor, from their first frame
- [x] Where the compositor does not draw it (switched off, another compositor, a menu out of the menu bar), the menu keeps the opaque form, and changes when the answer changes while it is open
- [x] A closing menu keeps its look until it is gone, and nothing is told of a surface that has gone
- [x] Each new check seen to fail with its fault put back; the whole framework run and the desktop's read
- [x] The price from the press to the first frame, with and without the blur, measured the same way as in kit/docs/overlays.md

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
- 2026-12-25T09:07Z With the renderer patch, on a hosted runner: every menu's first frame shown now has its content whole, and that check is red with presence opt-in taken back. The earlier faults are each caught.
  - Price, press to first frame, blurred against opaque: CPU 23.3 against 23.1 ms, software GPU 27.3 against 26.8 ms.
  - Still open: the submenu case of the check, a flick check (a menu cannot scroll yet, so it is in a popover's list now), and the font smoothing, which made no difference with the CPU painter.
- 2026-12-25T09:19Z The renderer patch keeps the text setting too: a popup's letters are alike on Linux with and without it, because the renderer's default there is already ours. On macOS its default is another one, and menus in a surface of their own run there too (behind the same switch). To be shown once on a macOS runner.
- 2026-12-25T09:27Z Font smoothing shows on macOS, where the renderer's default differs, so it stays in the renderer patch.
  - A row's letters, hosted macOS trial (run 51762049912):
  - popup with the setting against the same menu in its window: the same, once the one pixel between the two captures is taken out (light 0 difference, dark 0.007 at most);
  - popup with the setting taken back: about 210 of 1600 pixels differ, visibly heavier.
- 2026-12-25T09:40Z Final hosted run gh-51762719137 passed: 217 PASS and no FAIL over the new check and the four parts beside it, and each fault seen red where expected.
  - Price, press to first frame, blurred against opaque: CPU 22.2 against 22.1 ms, software GPU 25.0 against 24.6 ms.
  - Waiting for the renderer patch to be on the fork; then the pin, and the whole kit run.
- 2026-12-25T09:52Z The renderer's pin and the joint tree.
  - The two patches are in the renderer's fork (`47666740` a popup's settings, `a49ff3f1` two pointer shapes; tag `pin-2026-12-25o`).
  - `kit/joint-r` at 0ca825699 holds main, this piece (90f0b8e32), T1441 (ef7535aba), T100 (518b9e76a) and the new pin.
  - I looked at the pictures of the hosted job: the menu and its submenu blur what lies behind them, half over the window and half over the one behind; with the blur off the menu is opaque; the same menu inside its window is as before.
  - Plain tests on that tree: 0 failed. The whole kit run is 51766002857, the desktop run 51766005923. It lands on a green reading of both.
- 2026-12-25T10:22Z assigned: kit-coordinator
- 2026-12-25T10:22Z Accepted by the coordinator at 90f0b8e32. On the joint tree the arm64 and macOS jobs of kit run 51766002857 are read: 0 FAIL, main's counts and 44 new checks of this piece; the desktop run 51766005923 is green on both processor types. The x86_64 jobs are still running.
- 2026-12-25T10:44Z checked: A menu, a select's list, a context menu and a submenu that leave their window show the desktop's blur behind them on our compositor, from their first frame
- 2026-12-25T10:44Z checked: Where the compositor does not draw it (switched off, another compositor, a menu out of the menu bar), the menu keeps the opaque form, and changes when the answer changes while it is open
- 2026-12-25T10:44Z checked: A closing menu keeps its look until it is gone, and nothing is told of a surface that has gone
- 2026-12-25T10:44Z checked: Each new check seen to fail with its fault put back; the whole framework run and the desktop's read
- 2026-12-25T10:44Z checked: The price from the press to the first frame, with and without the blur, measured the same way as in kit/docs/overlays.md
- 2026-12-25T10:44Z done

## Result

On main in 7d6724d79: a menu, a select's list, a context menu and a submenu that leave their window have the desktop's blur behind them from the first frame, and are opaque where nothing draws it; kit run 51766002857 and desktop run 51766005923, read job by job.
From the press to the first frame it costs nothing that can be measured on a hosted runner (CPU 22.2 against 22.1 ms, software GPU 25.0 against 24.6 ms).
Menus still stay in their window by default (T535). Left for that: a frame at 60 Hz on the laptop, the owner's look, and a menu out of the menu bar, whose blur the compositor does not draw yet. When the blur is turned off under an open menu, what lies behind shows sharp for a frame or so.
