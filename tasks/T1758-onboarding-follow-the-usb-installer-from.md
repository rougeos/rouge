---
id: T1758
title: Onboarding — Follow the USB installer from disk choice to restart
status: queued
owner: Onboarding integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:11Z
parent: T497
---

## Goal

Use the OS stand-in for T1561 to check what setup can tell a person before and after a disk is chosen. Keep this separate from the T497 design round.

Use generated replies only. The stick has no network. T1757 takes the computer’s answers to the new disk. Account creation and the network choice belong on the installed system.

## Done when

- [ ] Trace all four example disks, the required confirmations and each terminal outcome against the stand-in. Record any point where the screen would have to guess.
- [ ] Demonstrate a replay with no disk access, including a changed disk and a lost connection. Identify which actions can safely be offered after interruption.
