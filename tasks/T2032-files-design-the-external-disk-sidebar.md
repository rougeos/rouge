---
id: T2032
title: Files — Design the external disk sidebar and safe eject
status: in-progress
owner: apps-disk-design
area: apps
created: 2026-12-27
updated: 2026-12-27T11:43Z
parent: T2031
---

## Goal

Try a connected external disk in the existing Files sidebar. Let someone open a volume, recognize a read-only disk and eject the whole device. Make the difference between a busy drive, a safe eject and a lost connection clear.

Use generated data in a focused canvas. Include a disk with two volumes and another disk using the same label. Keep Home and Favorites separate from these locations.

## Done when

- [ ] The design opens from the task and shows the actions and outcomes. The owner reviews the proposed interaction.
- [ ] After design approval, verify the chosen design and hand it back for integration with the system in T2031.

## Log

- 2026-12-27T11:42Z started: Designing a Files preview with generated disks, including the difference between safe eject and a lost connection.
- 2026-12-27T11:43Z The Files browser already has nested sidebar items and a trailing action in Kit. T111 reserves the message naming the app for the system. The design will simulate that message separately from Files.
