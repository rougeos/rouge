---
id: T2669
title: Files — Choose a folder inside an external drive when an app asks
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-31T07:05Z
blocked: When Photos asks you to pick a folder on an external drive, is it clear when you’re just browsing and when you’re giving Photos access? Double-click DCIM to browse. Select it once and press Choose to grant access in the example.
waiting: the owner
parent: T2668
preview: canvas kit/t2669-folder-preview: Apps/Files/Choose a Folder on a Drive
---

## Goal

When an app asks for a folder, the person can share a folder on an external drive (D456). Give them guidance before they try to share the whole drive.

Kit handles the corresponding rule in the desktop portal in T2668. Keep the current dialog layout and the separate access design review in T659.

## Thread

- 2026-12-30T00:24Z agent, iteration 1: Photos is asking for a folder on the sample drive Travel. The message beside Choose explains why the whole drive is unavailable.
  - Select DCIM once and press Choose to see what Photos would receive. Choose Again resets the example. Double-click DCIM to browse inside it.
  - This preview uses sample files and grants no access. Is the difference between browsing and sharing clear?

## Done when

- [ ] The folder dialog explains why the whole external volume cannot be chosen and prevents confirmation by mouse or keyboard.
- [ ] A folder inside the drive works. Opening and saving individual files at the top still work, and other locations keep their existing behavior.
- [ ] Review the change with Kit and verify the dialog on both architectures in the desktop cycle.

## Log

- 2026-12-30T00:20Z started: Kit is updating the portal in T2668. Check which external locations the Files chooser can reach and how it distinguishes app requests from Copy and Move.
- 2026-12-30T00:20Z Desktop 78 candidate 80e415679d and the T659 preview both refuse app requests for folders. Files uses a folder selection only for its own Copy and Move. A separate cache for external volumes currently serves browser windows alone.
  - The Kit example can send its current folder when nothing is selected. Asked Kit to check that example with T2668. The portal change can land independently. Keep the production route off.
- 2026-12-30T00:21Z Kit confirmed that the example deliberately offers the current folder to other framework callers. It will stay separate from Files.
  - Prepare one Open Preview for the drive and a folder inside it. Keep the access choices in T659 and automatic opening in Q402 separate.
- 2026-12-30T00:22Z Kit normally selects the first available row on Return when nothing is selected (T2571). In the drive example, leave Choose disabled until the person selects a folder. Use double-click or Open to browse.
- 2026-12-30T00:22Z The desktop 78 candidate had no matching preview module. Using main at 76fddc7733 for the design. Files, Kit components and the dependency lock match the candidate byte for byte. The matching native module is already available.
- 2026-12-30T00:24Z Added the Photos example on the sample Travel drive. The footer explains the limit and names the selected folder. Opening a folder browses it, while Choose shows the sample result.
  - Reviewed the four source changes. Only the fake supplies an app folder request. No live request, drive, permission or transfer changes. The coordinator has the type and drawing checks.
- 2026-12-30T00:24Z preview: canvas kit/t2669-folder-preview: Apps/Files/Choose a Folder on a Drive
- 2026-12-30T00:24Z Reviewed the Files changes at 449dafe43f. The type check passed and the dialog drew in light and dark. At the top of Travel the accessibility tree reports Choose disabled and gives the explanation with the button.
  - This is a local preview with sample folders. Keyboard and pointer checks and both installed architectures follow design approval.
- 2026-12-30T00:24Z blocked: Waiting for review of iteration 1. Before enabling app requests for folders, connect the external volume chooser in T2031 and the access choice in T659, then verify with the portal in T2668.
- 2026-12-30T02:04Z Read the Kit and portal change on kit/joint-78 at 7fba9ab6bb. Both reject the top of an external drive, even through another path. A folder inside it is eligible. Opening and saving individual files at the top are unchanged.
  - Iteration 1 already explains that the person must choose a folder. It remains a preview. For the installed trial include a second path to the drive and a nested mount. A path alone cannot establish that the folder may be shared.
- 2026-12-30T03:38Z Desktop 78 includes the drive-root rule from T2668. The four Files sources for this preview on main still match the starting point of iteration 1. Keep app folder requests off until the owner reviews the dialog and we can check it with T2031, T659 and Kit.
- 2026-12-31T07:05Z blocked: When Photos asks you to pick a folder on an external drive, is it clear when you’re just browsing and when you’re giving Photos access? Double-click DCIM to browse. Select it once and press Choose to grant access in the example.
