---
id: T1537
title: Battery: its history and the charge limit survive a restart
status: done
owner: t379-battery
area: os
created: 2026-12-25
updated: 2026-12-25T10:55Z
parent: T379
---

## Goal

The battery's history, and the choice to limit its charge, survive a restart. Today the image forgets both at every start, because the program that keeps them (UPower) writes to a folder in memory.

The report is T379's: the folder moves to the machine's encrypted area. No recorder of ours. It gives Settings seven days of level and charging.

## Done when

- [x] History written before a restart is there after it, and after the program is killed; an account with no rights reads it
- [x] A computer without the encrypted area starts and shows live values as today
- [x] The folder has a limit of its own, and a full folder does not stop the battery's display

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
- 2026-12-25T09:22Z checked: History written before a restart is there after it, and after the program is killed; an account with no rights reads it
- 2026-12-25T09:22Z checked: A computer without the encrypted area starts and shows live values as today
- 2026-12-25T09:22Z checked: The folder has a limit of its own, and a full folder does not stop the battery's display
- 2026-12-25T09:22Z Run 51756881581 on base/battery-history at 8fb85f154 passed (41 min): the machine group and all accounts tests.
  - BH1 passed every check in 83 s; SV14, MS1 and MS2 passed.
  - The machine job took 867 s against 695 s in main's run 51744577684: 84 s is BH1, and most of the rest is the once-per-run sealing check, which this selective run put in this group.
  - Ready for the coordinator to land. The charge limit itself still needs a real battery.
- 2026-12-25T09:26Z Last run: base/battery-history at 43d80156d merges the sixteenth desktop's branch and T1538's, both clean; local checks and the harness's unit tests pass. Pushed with no job words (a full run).
- 2026-12-25T09:37Z Run 51762774400 was red in both image jobs: presets.bst (T1538) did not load, and its check had no grep to run.
  - Both fixed on base/battery-history; the whole element graph loads with bst show. Pushed again with no job words.
- 2026-12-25T10:29Z Full run 51764232647 at 63dcd58a08: 258 pass, 6 recorded, 1 fail (G14, in integrity play).
  - F24 and BH1 pass. Machine group 13.8 min. One person-time row over 80 % of its limit: PT-FN start, 24.48 s of 30.
  - G14 is T1538's: its test player's oversize answer had the bus close its connection. T1538's author has pushed a test change (d4f938b8a) and its integrity play run 51770085276 is in progress. I pushed nothing.
- 2026-12-25T10:55Z done

## Result

On main since 2026-12-25. The battery's history (seven days) and the choice of a charge limit survive a restart. They are in the computer's encrypted area, each with a limit of its own; without that area they stay in memory, as before.
- Any account reads the history through UPower.
- Checked by BH1 on the image, over a kill, a restart and with a full folder. The charge limit itself can only be tried on a real battery.
