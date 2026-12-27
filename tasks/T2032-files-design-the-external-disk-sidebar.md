---
id: T2032
title: Files — Design the external disk sidebar and safe eject
status: in-progress
owner: apps-disk-design
area: apps
created: 2026-12-27
updated: 2026-12-27T11:51Z
blocked: Waiting for the owner to review the external disk grouping and eject states in Open Preview.
waiting: the owner
parent: T2031
preview: canvas kit/t2032-external-disks: Apps/Files/External disks/Browse and eject; Apps/Files/External disks/Disk in use; Apps/Files/External disks/No eject confirmation; Apps/Files/External disks/Unexpected disconnect
---

## Goal

Try a connected external disk in the existing Files sidebar. Let someone open a volume, recognize a read-only disk and eject the whole device. Make the difference between a busy drive, a safe eject and a lost connection clear.

Use generated data in a focused canvas. Include a disk with two volumes and another disk using the same label. Keep Home and Favorites separate from these locations.

## Thread

- 2026-12-27T11:51Z agent, iteration 1: Files groups volumes under each disk. The disks and the system’s busy message are simulated.
  - Open both Archive volumes. The one on Field SSD is read-only. Eject Field SSD from its sidebar row or the toolbar to eject both its volumes together.
  - Try Home or USB Drive while you wait. Compare the confirmation with Disk in use, No eject confirmation and Unexpected disconnect.
  - your turn: Is the grouping clear, and can you tell when it’s safe to unplug? What would you change?

## Done when

- [ ] The design opens from the task and shows the actions and outcomes. The owner reviews the proposed interaction.
- [ ] After design approval, verify the chosen design and hand it back for integration with the system in T2031.

## Log

- 2026-12-27T11:42Z started: Designing a Files preview with generated disks, including the difference between safe eject and a lost connection.
- 2026-12-27T11:43Z The Files browser already has nested sidebar items and a trailing action in Kit. T111 reserves the message naming the app for the system. The design will simulate that message separately from Files.
- 2026-12-27T11:47Z The proposal groups volumes under their disk and uses the same eject action in the sidebar and toolbar. A lock and an access column identify read-only storage. Only a confirmed eject permits the unplug message.
- 2026-12-27T11:50Z Eight states drew in both appearances with the existing native module. The first busy dialog blocked the canvas controls. Kit’s Preview wrapper fixed that.
  - The toolbar names the disk for assistive technology. T2038 tracks the missing per-disk action names in the shared sidebar. Next, replace the empty table during eject and keep the busy message inside the window.
- 2026-12-27T11:51Z The coordinator reviewed the revised pictures. Pending and unconfirmed eject now have separate instructions. Only a confirmed reply says the disk can be unplugged.
  - Focused Files types passed. The four preview entries drew offscreen in light and dark. The module matches the worktree and the preview socket paths fit.
  - The toolbar announces the target disk. Kit T2038 covers per-row names for the sidebar eject buttons. No real disk or system service was used.
- 2026-12-27T11:51Z preview: canvas kit/t2032-external-disks: Apps/Files/External disks/Browse and eject; Apps/Files/External disks/Disk in use; Apps/Files/External disks/No eject confirmation; Apps/Files/External disks/Unexpected disconnect
- 2026-12-27T11:51Z blocked: Waiting for the owner to review the external disk grouping and eject states in Open Preview.
