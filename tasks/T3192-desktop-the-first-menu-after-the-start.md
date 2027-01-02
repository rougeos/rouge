---
id: T3192
title: Desktop: the first menu after the start can miss its key, and the program stands still for seconds
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T05:59Z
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
