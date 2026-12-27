---
id: T2208
title: Desktop: a key switches between the open apps and windows
status: in-progress
owner: t2208-switch-windows
area: kit
created: 2026-12-27
updated: 2026-12-27T22:08Z
---

## Goal

Command-Tab does nothing on our desktop today, and there is no dock yet: a window that is wholly covered can hardly be reached.

The page on the Command key has the line "App switcher: not built" (`kit/docs/proposals/command-key.md`). With Command as the shortcut key it is Command-Tab, as on a Mac; with Control it is Alt-Tab.

Behavior follows the classic macOS (D63). The look is a design round with the owner first.

The overview of all windows (T801) and the dock (T780) are tasks of their own.

## Done when

- [ ] A short study from public sources: what the key does on a Mac, Windows and GNOME, between apps and between one app's windows, with minimized windows and several desktops
- [ ] Drawn in the canvas over the desktop as it is, with our own icons and material: few and many apps, two windows of one app, light and dark, and played as it moves
- [ ] The owner has chosen; a record says what the keys do
- [ ] Built: the key is the compositor's own, no app can take it or hold it up, the switcher shows within one frame of its delay and never blank; checks under our compositor, each seen failing first

## Log

- 2026-12-27T21:44Z assigned: t2208-switch-windows
- 2026-12-27T21:44Z started
- 2026-12-27T21:46Z Study done from public sources (Mac, Windows, GNOME) and the desktop's code read. A one-page plan is with kit-coordinator: apps as the classic macOS, two looks, the states, two draft questions. Nothing is drawn yet.
- 2026-12-27T21:47Z kit-coordinator accepted the plan with changes: the round asks two things (which look; what Alt-Tab does with Control). Look B shown in both forms (apps, windows). Drawing now.
- 2026-12-27T21:58Z Drawn on kit/t2208-switcher (9b72c5b57): 23 states in two looks, one screen to play, and the study page kit/docs/proposals/switching-windows.md. Pictures looked at in light and dark. A hosted run is playing the entry with a real pointer and keys; after it the pictures go to kit-coordinator.
- 2026-12-27T22:08Z Pictures of 23 states, light and dark, are with kit-coordinator, with the text of the two questions (branch at 5960d9145). The play entry went through a hosted trial with pointer and keys: 20 passed, 0 failed (gh-52178594975). Nothing is posted to the owner.
