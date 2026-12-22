---
id: T574
title: Launch files: a kept app's unit follows the graphical session, and survives a compositor that restarts
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T20:12Z
---

## Goal

Found by the OS side on 2026-12-22, writing Files into the image (T519).

The unit file the framework generates for an app that runs without a window has no After= or PartOf= for the graphical session's target; the image adds both with a drop-in of its own. If the generator wrote them, the drop-in could go.

With PartOf= and the unit's start limit (3 starts in 60 s), a compositor that dies and comes back several times in a minute could leave the app's unit failed at its limit. The launch design says a launch resets it; nobody has verified that.

## Done when

- [ ] The generated unit of an app that runs without a window is ordered after the graphical session and stops with it; the image's drop-in for Files is no longer needed (told to the OS coordinator)
- [ ] A check: the compositor restarted four times in a minute, then a launch of the app opens its window
- [ ] Checked by the coordinator and on main
