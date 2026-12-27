---
id: T1955
title: Game mode: the game gets more of the computer, other programs less
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T04:52Z
parent: T274
---

## Goal

When a game fills the screen, it gets more of the computer and other programs get less.

The owner, 2026-12-27, answering T1668, point D: "Yes. It should allocate more resources to the game and throttle other programs."

What was put to the owner and accepted: it starts by itself when a game fills the screen, with a visible sign and a way to turn it off. It holds back notifications and updates. The processor runs at full speed only when plugged in.

Our own interface still comes first (D182): the way back to the desktop and a volume key work at once, whatever the game does.

This task is the base's half: the game's share of the processor, the memory and the disk, what is held back, and the power mode. Knowing that a game is in front, the sign and the notifications are the desktop's half.

## Done when

- [ ] Measured on the test PC with a real game or a stand-in for one, beside a build that takes every core: the game's frames with and without the mode
- [ ] The words between the desktop and the base are agreed: a game is in front, it has ended
- [ ] Other programs get less while it is on, and everything is as before when it ends, also when the game or the desktop crashes
- [ ] Preparing an update waits while it is on
