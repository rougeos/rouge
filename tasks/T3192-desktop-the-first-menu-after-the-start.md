---
id: T3192
title: Desktop: the first menu after the start can miss its key, and the program stands still for seconds
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T07:58Z
parent: T3191
---

## Goal

The first press of the system menu's key after the desktop has started opens the menu.

Found while T3191 was repaired, on hosted runners with 32 busy processes: in the first round after the start the press can be lost, and a second one 8 seconds later too. Later rounds missed none.

- The desktop's program stands still for 1.6 to 4 seconds at its first menu
- In one log the menu was marked open with nothing usable shown, and the second press closed it
- In that log a popup also appeared late, though the compositor is meant to refuse a late one

It matters at every sign-in, on a slow computer most.

## Done when

- [ ] The first menu after the desktop starts opens at the first press on a loaded machine, with a check that fails without the repair
- [ ] Known what the 1.6 to 4 seconds are spent on, measured

## Log

- 2027-01-02T07:14Z started
- 2027-01-02T07:15Z Measuring first: checking which profilers a hosted runner has (runs 53264937990 and one on x86_64).
- 2027-01-02T07:20Z Trial probe on the branch (menu_probe.py, to be removed): first presses timed with threads and log lines; runs 53265197485 (x86_64) and 53265213650 (arm64).
- 2027-01-02T07:35Z Figures so far, arm64 hosted (run 53265743459): pressed 0 to 8 s after the bar came, unloaded 47-68 ms to the menu, with 32 busy processes from before the start 243-526 ms; no stall of seconds. T3191's stalls came with the load started just after the program's start and the key at once: measuring that now (runs 53266957782, 53266963562).
- 2027-01-02T07:43Z Reproduced on hosted arm64 and x86_64 (32 busy processes started just after the program, key at once): 2 misses in 16 first presses, no menu in the compositor's 250 ms. Unloaded the first menu is ready in 6-10 ms against 3-4 ms later, so there is no one-off stall of seconds: it is the first press's chain (first render 20-60 ms of wall time, then the menu waiting for the work list) on starved processors. Trying: the helper connects to the system bus at its start, not at the first opening (runs 53267707094, 53267711931).
- 2027-01-02T07:58Z Where the first press's extra goes under the late load (medians, 10 rounds, both processors): key to menu granted 160-190 ms at the first press, 92-96 at the second. The parts: the JS open +15 ms, asking the helper +25-30, the helper's bus connect and read +30, the popup +20. Connecting to the bus at the helper's start gains only 10-20 ms. Next A/B: read the work list once at the start (no Rust change), with and without still waiting for a fresh list.
