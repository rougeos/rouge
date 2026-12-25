---
id: T1537
title: Battery: its history and the charge limit survive a restart
status: in-progress
owner: t379-battery
area: os
created: 2026-12-25
updated: 2026-12-25T08:40Z
parent: T379
---

## Goal

The battery's history, and the choice to limit its charge, survive a restart. Today the image forgets both at every start, because the program that keeps them (UPower) writes to a folder in memory.

The report is T379's: the folder moves to the machine's encrypted area. No recorder of ours. It gives Settings seven days of level and charging.

## Done when

- [ ] History written before a restart is there after it, and after the program is killed; an account with no rights reads it
- [ ] A computer without the encrypted area starts and shows live values as today
- [ ] The folder has a limit of its own, and a full folder does not stop the battery's display

## Log

- 2026-12-25T08:25Z started
- 2026-12-25T08:29Z Drop-in, area.d limits, BH1 and its guest script written on base/battery-history; trying them in a small VM on the Mac.
- 2026-12-25T08:39Z For this task's result, to the Apps coordinator (nothing of it is built here). Three questions of the Settings page.
  - App list: there is no honest energy figure per app. I recommend 'Processor use by app', labelled as not energy, or no list at first.
  - Charge limit: the system offers on or off, about 80% where the driver takes a value; show it only where offered. I recommend a switch, not a level the person chooses.
  - Who sees the history: it is the computer's battery, not a person's, and any account can already read it. I recommend everyone.
- 2026-12-25T08:39Z Built on base/battery-history (not pushed; the coordinator reads the head first).
  - Tried in an aarch64 VM on the Mac with main's image and the drop-in laid in at run time: history there after a restart and a kill, read by nobody, shown with a full folder; with no area, saved in memory; without the drop-in, lost at restart.
  - Found there: a bind mount with a missing source takes StateDirectory= and ReadWritePaths= for the same path with it, so the mounts are on folders inside /var/lib/upower.
  - Not run: BH1 itself and SV14 (x86_64, in CI), and the drop-in as the image installs it.
  - The charge limit needs a real battery: only its folder is checked.
- 2026-12-25T08:40Z Head 8fb85f154 read and accepted by the coordinator; pushed with the machine group and the accounts tests named.
