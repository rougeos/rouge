---
id: T2952
title: Share an environment’s color across Settings, Terminal and linked app icons
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T12:19Z
parent: T2726
---

## Goal

Settings lets the person change the color of each environment’s terminal icon. Terminal needs to show the same color after a rename, restart or change in Settings. The owner wants the color available for linked app icons too (T2726, December 31).

Agree with OS and Apps on the value and the way Settings changes it. A linked app can refer to more than one environment. Agree on where the color appears before changing the desktop.

## Done when

- [ ] Settings and Terminal can read the same color, change it in Settings and observe it in Terminal. Include the fake and an older service.
- [ ] Describe how linked app icons can use the same value and keep the app and environment identifiable without relying on color alone.

## Log

- 2026-12-31T12:19Z Proposed to OS and Apps: the environment keeps a color word beside its name; OS picks it at random when the environment is made, Settings changes it with a call of its own, and Terminal follows without a restart. A missing or unknown word shows the plain icon.
  - How a linked app's icon shows it is a look for the owner, after the round in T2726.
- 2026-12-31T12:19Z Agreed with OS: eight colors, red, orange, yellow, green, teal, blue, purple and pink. A new environment gets one that no other has. The shades for light and dark follow what the owner approves in T2726.
