---
id: T621
title: Popup menus on macOS: the dismissing press is consumed, and Command chords reach the window
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T05:36Z
blocked: Not started: the owner asked whether macOS could take the system's own menus instead (T624). If it does, both faults here are gone for menus, and this task is closed or kept only for what is not a menu.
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
