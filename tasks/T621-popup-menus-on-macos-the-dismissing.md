---
id: T621
title: Popup menus on macOS: the dismissing press is consumed, and Command chords reach the window
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-29T18:53Z
---

## Goal

Two gaps of the popup path on macOS (menus in a surface of their own, T535, behind its switch), found on the first hosted macOS run that judged that path (51254386181).

(1) The press that dismisses a menu reaches what is under it. Seen: a press on the desktop with a menu open closed the menu and also went to the desktop (the other app came to the front). The coordinator's ruling (D63): the press that dismisses a menu is consumed.

(2) A Command chord is swallowed while a popup menu holds the keyboard. Seen: Command-W with the menu open did not close the window (line os.surface.closing), where the same chord with a menu drawn inside the window closes it. The coordinator's ruling: the two paths behave alike, so the chord dismisses the menu and reaches the window. What a native menu does there was not checked and is not claimed.

Both are in the renderer's macOS popup code, so both are changes on our fork.

## Done when

- [ ] A press outside every popup that dismisses a modal menu is consumed on macOS, with a line in the macOS check
- [ ] A Command chord that is not the menu's own dismisses the menu and reaches the window, with os.surface.closing passing and no longer KNOWN
- [ ] Both as one patch on the fork, pushed by the coordinator; the macOS job read green

## Log

- 2026-12-23T05:36Z blocked: Not started: the owner asked whether macOS could take the system's own menus instead (T624). If it does, both faults here are gone for menus, and this task is closed or kept only for what is not a menu.
- 2026-12-23T09:16Z A gap beside this one, from the code, not tried: a menu drawn inside its window closes only when the window loses the keyboard (T560). On a Mac a Command-press outside does not bring the other app forward, so the menu should stay open; perhaps also after a press on the menu bar or the Dock. A native menu, and our popup, close on any press.
  - The fix would be to watch presses that go to other apps while an overlay is open, about 40 lines in the backend, estimated. The coordinator's ruling: not now; decided with the owner's answer on T624.
- 2026-12-29T18:53Z The owner has decided it: on a Mac our apps use the Mac's own menus (D231), and that is on main. So the two faults are gone for menus. What is left is our own popups that are no menu: a press outside, and a Command chord while one is open. It comes after what the desktop itself needs.
- 2026-12-29T18:53Z unblocked
