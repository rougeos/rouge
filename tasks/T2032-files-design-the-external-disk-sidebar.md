---
id: T2032
title: Files — Design the external disk sidebar and safe eject
status: in-progress
owner: apps-disk-design
area: apps
created: 2026-12-27
updated: 2026-12-27T12:12Z
blocked: Waiting for owner feedback on the external disk sidebar and the two matching drives in Open Preview.
waiting: the owner
parent: T2031
preview: canvas kit/t2032-external-disks: Apps/Files/External disks/Browse and eject; Apps/Files/External disks/Matching disks; Apps/Files/External disks/Disk in use; Apps/Files/External disks/No eject confirmation; Apps/Files/External disks/Unexpected disconnect
---

## Goal

Try a connected external disk in the existing Files sidebar. Let someone open a volume, recognize a read-only disk and eject the whole device. Make the difference between a busy drive, a safe eject and a lost connection clear.

Use generated data in a focused canvas. Include a disk with two volumes and another disk using the same label. Keep Home and Favorites separate from these locations.

## Thread

- 2026-12-27T11:51Z agent, iteration 1: Files groups volumes under each disk. The disks and the system’s busy message are simulated.
  - Open both Archive volumes. The one on Field SSD is read-only. Eject Field SSD from its sidebar row or the toolbar to eject both its volumes together.
  - Try Home or USB Drive while you wait. Compare the confirmation with Disk in use, No eject confirmation and Unexpected disconnect.
  - your turn: Is the grouping clear, and can you tell when it’s safe to unplug? What would you change?
- 2026-12-27T12:12Z agent, iteration 2: Matching disks shows two simulated 500 GB drives, both named “Atlas 7”. The sidebar and eject confirmation show Disk 1 and Disk 2 separately from the name.
  - With Archive open on Disk 2, eject Disk 1 from the sidebar. Disk 2 should keep its number and its files.
  - The toolbar names its target for screen readers. Kit is still working on the sidebar’s spoken names.
  - Is it clear which drive is safe to unplug and which is still open?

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
- 2026-12-27T12:08Z started: Adding a generated pair of identical drives to try the distinguishing number Kit proposed. No owner reply yet on the first iteration.
- 2026-12-27T12:08Z unblocked: The existing owner review stays open while the matching-disk case is added. Sidebar supports a secondary badge, so the identifying number can remain separate from the label.
- 2026-12-27T12:10Z The matching disks both use the literal label Atlas 7, a 500 GB capacity and the same two volume names. Disk 2 appears separately in the sidebar and outside the quoted label in the toolbar.
  - The simulated service keeps the second number with its attachment. Only the pending request itself can receive an eject confirmation.
- 2026-12-27T12:11Z Files types and the five focused entries passed the design checks. The tree gives the toolbar action the name Eject “Atlas 7” (Disk 2).
  - Separate offscreen examples show the same number after a reorder or after the first disk is ejected. Both light and dark drew. This is generated data only.
- 2026-12-27T12:11Z The first notice originally named only Atlas 7. That could refer to the disk still open. The revised preview identifies both as Disk 1 and Disk 2 once names match.
  - The focused type check passed and all five entries drew again in both appearances. A separate picture shows Disk 1 ejected while the toolbar still offers to eject Disk 2. Sent the pictures to the coordinator.
- 2026-12-27T12:12Z preview: canvas kit/t2032-external-disks: Apps/Files/External disks/Browse and eject; Apps/Files/External disks/Matching disks; Apps/Files/External disks/Disk in use; Apps/Files/External disks/No eject confirmation; Apps/Files/External disks/Unexpected disconnect
- 2026-12-27T12:12Z Reviewed light and dark pictures, including each disk leaving and a change in row order. The confirmation names Disk 1 when Disk 2 stays open. The toolbar and heading still identify Disk 2. Both sidebar buttons still say Eject Disk. T2038 and T2046 address the remaining spoken names.
  - Open Preview now includes Matching disks alongside the previous four entries.
- 2026-12-27T12:12Z blocked: Waiting for owner feedback on the external disk sidebar and the two matching drives in Open Preview.
