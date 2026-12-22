---
id: T430
title: Desktop: an early menu bar, as a piece of the shell
status: in-progress
owner: menu bar agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:36Z
---

## Goal

An early menu bar as a real piece of the shell, on the laptop.

The owner, 2026-12-21, after trying the desktop on the laptop with the Mac hardware's coordinator:

"Now that we've been abke to test the desktop on qbookair with the mac coordinator, I'd love to have an early version of the menu bar + the rounded corners on the wallpaper."

The look is the one the owner tried in the canvas and kept building on (T133, T225, T226): a black bar along the top, outside the desktop, with the desktop in a rounded area under it.

Early means: what is true and cheap, nothing faked.
- The bar itself: black, along the top edge, its space reserved from its first commit, never taking the keyboard.
- At its start: the name of the app whose window has the focus.
- At its end: the time and date, and the battery where the machine has one.
- Not yet, and absent rather than drawn as dummies: an app's menus (they wait for the command system, T094), the status items that need the base system (T197), panels, notifications.

A visual change: it is shown to the owner first, in the focused canvas and on the laptop, and its checks are written after the owner says the design is right.

## Done when

- [ ] A canvas entry shows the bar over fake data, and the task's preview opens it; the owner's remarks are answered in the task's thread.
- [ ] The piece runs on the laptop in the owner's session, started as a piece of the shell, with the focused app's name, the time and the battery true.
- [ ] The owner says the design is right; then: its checks, its place in the image's session, and the workflow's verdict.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:34Z started
- 2026-12-22T04:35Z From the Mac hardware's coordinator: the laptop's image holds a framework from 286 commits before main (before the localization package and the renderer update); a trial bundle goes under a folder that does not survive a restart, with a piece file in the machine's shell.d folder, removed after; the battery shows under the kernel's generic power-supply files (level and charging state), with nothing specific to the machine.
  - Ruled by the coordinator: the bar is written on main and not built against the old commit. Order for the owner: the bar in the focused canvas first; the rounded corners on the laptop as soon as T431's commit is green (they need only the trial compositor); the bar on the laptop when the laptop's image has the new framework pin.
- 2026-12-22T04:36Z Branch kit/t430-menubar from origin/main (d62aa6d7). Read the pieces (dev-strip, shell-background), the black bar of the Desktop prototype and T133, T225, T226.
  - The bar's values, from the prototype as the owner saw it: 28 pt, black, inks white at 90%, the app's name 13/18 semibold in a 24 pt box with 8 pt sides, the status row 12 pt apart, icons 16 pt at stroke 1.75, the first and last ink 16 pt from the ends.
  - The laptop's framework is at 16fe7d76, before the localization package: the coordinator's ruling is to write the bar on main and try it on the laptop once the image takes the new pin.
  - The focus feed agreed with the compositor's agent (T431): a descriptor handed to shell pieces only (ROUGE_SHELL_FEED), JSON lines, the current focus first then one line a change.
  - Battery on the laptop: the generic power-supply files (type Battery, capacity, status), as the Mac coordinator read them.
