---
id: T2624
title: Installer: our system gets its place in the computer's own start list
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T14:33Z
---

## Goal

The installer adds an entry for our system to the list from which the computer's firmware starts, as the last step, when the installation is whole.

Today it writes none. A computer that has Windows first in that list would go on starting Windows after our installation, and the person would have to find ours in the firmware's menu. The test of T1619 writes the entry itself.

Windows keeps its own entry, unchanged. A power cut at any moment leaves a computer that starts one of the two.

## Log

- 2026-12-29T14:33Z started
- 2026-12-29T14:33Z Way chosen: the installer writes the two firmware variables itself after its last write; bootctl cannot write them alone. Building.
