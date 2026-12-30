---
id: T2357
title: Dev environments: linking an app, the two offers, the dialog and the apps menu
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-30T05:48Z
parent: T826
---

## Goal

A person links an app to an environment when they install it, when it first tries to run a command, or in Settings (D432).

The owner's words for the dialog are in D457: "Editor can read and change everything in work, including what you type in its terminals."

It waits for the base's links, and for the look of the permission dialog (T1734). The offer in Software and the page in Settings are Apps'.

## Done when

- [ ] The dialog never takes the keyboard by itself and is never behind the lock
- [ ] An app's icon opens the environment linked first, and its menu offers the others
- [ ] The menu bar shows the environment's name
- [ ] A no is remembered; closing the dialog is not a no

## Log

- 2026-12-30T05:14Z started
- 2026-12-30T05:14Z Began the desktop's dialog (branch kit/t2357-link-question). The icon's menu entries and the menu bar's name come after it.
- 2026-12-30T05:21Z The dialog is written and pushed (f3d97e0cd3). A change of the requests file now only asks again; a renamed environment is named anew, as the base's note asks. Waiting for the kit and desktop runs.
- 2026-12-30T05:48Z Also added for Settings and Software, as its own commit: who is linked to what (followed), link and unlink, and a stand-in for tests, in the same module.
  - First kit run: the other parts passed; my keyboard check was wrong in order (a press gives the card the keyboard), fixed. One failure is not ours: apps/settings' own test does not yet expect the word 'reached' of T2719.
  - Waiting for the second run and for a hosted job (pictures, and each check without its part).
