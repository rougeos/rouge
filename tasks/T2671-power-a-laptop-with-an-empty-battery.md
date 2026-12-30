---
id: T2671
title: Power: a laptop with an empty battery turns itself off cleanly, also asleep
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T00:26Z
parent: T086
---

## Goal

A laptop whose battery runs empty turns itself off cleanly, also when it is asleep (promise P6 of spec 22).

Today nothing of ours does that: the computer runs until the battery is empty and then stops at once. What was not saved is lost, and the disk is cut off in the middle of its work.

It is needed whether or not hibernation comes, and it is the first step of it.

## Done when

- [ ] Awake, a computer on battery is turned off cleanly before the battery is empty, after the person was told in time; seen with a virtual battery
- [ ] Asleep, it wakes before that point, and turns itself off cleanly without showing anything to whoever opens it
- [ ] Plugging in the charger at any point before stops it
- [ ] Agreed with the desktop: who warns, at which charge, in which words

## Log

- 2026-12-30T00:26Z started
