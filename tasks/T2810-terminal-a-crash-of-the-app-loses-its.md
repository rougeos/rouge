---
id: T2810
title: Terminal: a crash of the app loses its windows only, not the programs in them
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T20:25Z
parent: T2721
---

## Goal

The engine that reads a program's output is a library inside the app. If one of its own checks fails, the whole app ends.

The programs should live in a service of their own, so that they go on. To be settled before Terminal ships.

## Done when

- [ ] Programs and their history go on when Terminal ends without warning, and it shows them again as it starts
- [ ] A history that made Terminal end is not read a second time: it says so and shows the program as it is now
