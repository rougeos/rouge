---
id: T2669
title: Files — Choose a folder inside an external drive when an app asks
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T00:20Z
parent: T2668
---

## Goal

When an app asks for a folder, the person can share a folder on an external drive (D456). Give them guidance before they try to share the whole drive.

Kit handles the corresponding rule in the desktop portal in T2668. Keep the current dialog layout and the separate access design review in T659.

## Done when

- [ ] The folder dialog explains why the whole external volume cannot be chosen and prevents confirmation by mouse or keyboard.
- [ ] A folder inside the drive works. Opening and saving individual files at the top still work, and other locations keep their existing behavior.
- [ ] Review the change with Kit and verify the dialog on both architectures in the desktop cycle.

## Log

- 2026-12-30T00:20Z started: Kit is updating the portal in T2668. Check which external locations the Files chooser can reach and how it distinguishes app requests from Copy and Move.
- 2026-12-30T00:20Z Desktop 78 candidate 80e415679d and the T659 preview both refuse app requests for folders. Files uses a folder selection only for its own Copy and Move. A separate cache for external volumes currently serves browser windows alone.
  - The Kit example can send its current folder when nothing is selected. Asked Kit to check that example with T2668. The portal change can land independently. Keep the production route off.
