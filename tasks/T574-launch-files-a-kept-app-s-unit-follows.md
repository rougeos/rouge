---
id: T574
title: Launch files: a kept app's unit follows the graphical session, and survives a compositor that restarts
status: in-progress
owner: t310-lock
area: kit
created: 2026-12-22
updated: 2026-12-23T20:04Z
---

## Goal

Found by the OS side on 2026-12-22, writing Files into the image (T519).

The unit file the framework generates for an app that runs without a window has no After= or PartOf= for the graphical session's target; the image adds both with a drop-in of its own. If the generator wrote them, the drop-in could go.

With PartOf= and the unit's start limit (3 starts in 60 s), a compositor that dies and comes back several times in a minute could leave the app's unit failed at its limit. The launch design says a launch resets it; nobody has verified that.

## Done when

- [ ] The generated unit of an app that runs without a window is ordered after the graphical session and stops with it; the image's drop-in for Files is no longer needed (told to the OS coordinator)
- [ ] A check: the compositor restarted four times in a minute, then a launch of the app opens its window
- [ ] Checked by the coordinator and on main

## Log

- 2026-12-23T19:50Z assigned: t310-lock
- 2026-12-23T19:55Z started: The generator's part first; T796's hosted trial runs meanwhile
- 2026-12-23T19:57Z The generator writes After= and PartOf= the graphical session's target for an app that runs without a window (commit 04bbd3e48, branch kit/d-unit-session).
  - The app's unit has had no start limit since T693, so the goal's fault should be gone already; the check has to show it.
  - A finding on the goal's words: with the session's own compositor unit (three starts in 60 s), a fourth death in a minute ends the session. The check therefore takes that limit away and looks at the app's side only.
  - A trial runs on a hosted job: a real user manager and session bus, our compositor in a unit shaped as spec 34 says, Files with its generated unit, four kills, then a launch. Two cases that must fail go with it: the unit without the two lines, and with the old limit.
- 2026-12-23T20:04Z First trial (gh-51424730550): a user manager with its own bus runs inside a hosted job's container (systemd 259), and the generator's 15 unit tests pass. It stopped before the first case on a mistake of the check's own; repaired, second trial gh-51426275057.
