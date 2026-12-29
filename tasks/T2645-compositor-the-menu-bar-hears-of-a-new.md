---
id: T2645
title: Compositor: the menu bar hears of a new keyboard layout at once
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T19:09Z
parent: T2485
---

## Goal

After a keyboard layout was added in Settings, the menu bar could show it only at the next key press or movement of the pointer.

What the compositor wants done "soon" waited for the next event of any kind when it was asked for at the end of a turn of its loop. Seen once as a red check on main's run of the 74th build (52589163522): the bar was told more than three seconds late.

## Done when

- [ ] Whatever is to be done soon is done without another event, in every place that asks for it
- [ ] A check that is quiet before the change is red without the repair, on both processors
