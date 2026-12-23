---
id: T683
title: Compositor: an Electron app's menu logs a popup the library does not know
status: in-progress
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T09:08Z
---

## Goal

An app's own menu opens without an error in the compositor's log.

Read by the OS coordinator on the test machine on 2026-12-23, with a real Electron app (native Wayland): when its menu opened, the compositor logged once "surface missing from known popups", from the Wayland library it is built on.

The menu was drawn and closed correctly, so nothing is seen by a person today. It may hide a popup that is not tracked: not dismissed by a press outside, or left behind when its app ends.

## Done when

- [ ] The cause is known: the app, the library or our own popup code
- [ ] A popup in that state is dismissed by a press outside and goes with its app, with a check; or a reason why it cannot be left behind
- [ ] Fixed on our side, or a row in the desktop's upstream list

## Log

- 2026-12-23T09:03Z assigned: t451-window-align
- 2026-12-23T09:03Z started
- 2026-12-23T09:06Z Cause found by reading; nothing run yet. The line is the library's, for an order of requests the protocol allows.
  - An app closes a popup by destroying its xdg_popup, then attaching no buffer to the bare surface and committing. The library's commit check stays on that surface, finds no parent (the destroy cleared it), looks for the popup to raise an error on it, finds none, and logs the line.
  - Chromium's current source does this each time it hides a popup, and once more when it shows one again on the same surface. Which version the app on the test machine has was not read.
  - The library fixed it on 2026-12-21 (ffdc374943c7, after our pin): it returns early when the surface has no live popup. Its comment names GTK 4 as doing the same, so this is not only Electron.
  - Nothing found so far that a person could notice: the popup is dead to the compositor at the destroy, so it is not drawn, not hit, and its grab ends there (T583).
  - Next: a check with a client that does exactly this, then a row in the compositor's upstream list.
- 2026-12-23T09:08Z Check and upstream row written: 59a812ba4 on kit/t683-unknown-popup, not run yet.
  - The test client can now hide a menu as Chromium and GTK 4 do, and show it again on the same surface. The check (in popup_keyboard) looks at the picture, the keyboard, the grabs, a press outside, and the app ended with such a menu open.
  - It also fails on any other error or warning in the log, and says when the library no longer writes this line, so the row can go.
  - No change to the compositor's own code: nothing was found to fix there.
  - Remote job 20261223-090754-f5d1 is waiting in the line. It also breaks the code once, to see the check fail.
