---
id: T2357
title: Dev environments: linking an app, the two offers, the dialog and the apps menu
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-30T10:08Z
parent: T826
---

## Goal

A person links an app to an environment when they install it, when it first tries to run a command, or in Settings (D432).

The owner's words for the dialog are in D457: "Editor can read and change everything in work, including what you type in its terminals."

It waits for the base's links, and for the look of the permission dialog (T1734). The offer in Software and the page in Settings are Apps'.

## Done when

- [x] The dialog never takes the keyboard by itself and is never behind the lock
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
- 2026-12-30T06:03Z Committed, to push when the running kit run ends: a refresh settles when the watch ends during a reading (c936375dbe); a word of the service's that the desktop does not know reads as not linked, and no text promises that unlinking removes everything.
- 2026-12-30T06:24Z Pictures made off-screen on a hosted runner and looked at, light and dark: one environment, several, linked with the app open. The dialog's check had three faults of its own (a press before the keyboard check, a request asked again before the desktop had read that it was gone, the choice read from the wrong node); fixed at c0feaff60d. Running: each check without its part (hosted), and the kit run.
- 2026-12-30T06:52Z The dialog and the client for Settings and Software are at c0feaff60d. Every check of the dialog seen red without its part (hosted). Kit run 52694384802: the link part passes; two failures not ours (apps/settings' 'reached', repaired in the 79th build; app-menus.slow, which passed on the two runs before), so x86_64 was not run.
- 2026-12-30T06:52Z checked: The dialog never takes the keyboard by itself and is never behind the lock
- 2026-12-30T06:52Z First item ticked from the hosted and kit runs over a stand-in service; on an image it is not proven.
- 2026-12-30T06:53Z The coordinator looked at the dialog's pictures: right, with the owner's words of D457. The two red checks of its run are not of this change (Settings' one is repaired on main; the slow app menu is a known one). Its code is being read; then it goes into a build for image 33. Apps has the types.
- 2026-12-30T06:53Z Read whole by the coordinator. Two small repairs before it joins: a press counts only for the environment that was on the card when it was made, and an app with an invisible name is shown by its ID.
- 2026-12-30T07:09Z Both repairs from the review are in, with origin/main and T2690 merged: head 2454778f6f. A press is dropped when the card changes before the compositor judges it; an app with no visible name is asked about by its id. Dialog part on a hosted runner: all pass (gh-52699719067), and the name check fails without its repair; the app's node tests 75 of 75.
- 2026-12-30T07:10Z Read by the coordinator and joined to the 80th build (kit/joint-80, ab2fa691b9): a press counts only for what was on the card when it was made, and an app with no visible name is named by its ID.
- 2026-12-30T10:08Z On main with the 80th build of the desktop (2ccd649152). The full runs were green on both processors.
