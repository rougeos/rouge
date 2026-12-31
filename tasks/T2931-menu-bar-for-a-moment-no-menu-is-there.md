---
id: T2931
title: Menu bar: for a moment no menu is there while going from one title to the next
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:36Z
---

## Goal

The check app-menus.slow goes from an open menu to the next title while the app does not answer. In about one run of thirty it reads the bar at an instant where neither menu is there: the first has gone and "Loading…" has not come.

Seen on 29, 30 and 31 December, on both processors, so it is older than build 85. It is not known whether a frame like that is ever drawn (a blink that a person could see) or whether only the list for screen readers is read between two changes.

## Done when

- [ ] What a person sees in that moment is known, by the frames that the compositor drew
- [ ] If a frame without a menu is drawn, the two menus change in one step, with a check that is red without it; else the check reads drawn frames
