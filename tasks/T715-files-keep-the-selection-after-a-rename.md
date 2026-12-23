---
id: T715
title: Files — Keep the selection after a rename or a new folder
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:14Z
parent: T634
---

## Goal

Connect the existing local operations to the window that requested them. Select the new name in the saved window state after success. Preserve the original selection if the operation fails.

Keep the live actions out of the design sample. Use generated homes and the existing SQLite schema. Respect later navigation and selection changes.

## Done when

- [x] Follow the exact item key after success in the original window. Reopen the window and verify the saved result.
- [x] Exercise collisions, a second window, later selection changes, navigation away and back, and closing during an operation. Keep later user actions intact.
- [x] Review and land the nonvisual change after the Linux checks on both architectures.

## Log

- 2026-12-23T10:17Z started
- 2026-12-23T10:17Z Starting from f264bc542 with the existing window store and folder operations. A pending selection update must yield to later navigation and selection changes even if the original values return. A successful file operation and a failed SQLite update must remain distinct.
- 2026-12-23T10:20Z The window now saves selection only while the original operation is current. A different selection, folder visit, edit or window close retires the pending choice. A sort change remains in effect. After filesystem success a failed SQLite write returns notSaved instead of retrying the file edit.
  - Mac window-state checks passed 17 with three Linux skips. Files and Kit’s filesystem package at the base revision match T703, so an isolated Linux copy now overlays just the window store and its tests on the measured native build.
- 2026-12-23T10:20Z Local signed commit a462d728d is ready for review on kit/t715-files-selection. Typecheck and whitespace passed. All 55 Files checks passed on Linux arm64 using T703’s production module, including a native byte-key rename beside a colliding literal label and the real folder creation with an injected SQLite refusal. Queue time was 10s and the checks ran for 7.41s.
  - The test copy used the complete T703 tree with matching Files and Kit filesystem sources and the two exact changed files. It is an extra native check ahead of the hosted run. macOS passed 43 with 12 platform skips. T634 remains on generated rows. No push.
- 2026-12-23T10:20Z checked: Follow the exact item key after success in the original window. Reopen the window and verify the saved result.
- 2026-12-23T10:20Z checked: Exercise collisions, a second window, later selection changes, navigation away and back, and closing during an operation. Keep later user actions intact.
- 2026-12-23T10:21Z Reviewed the saved selection and native Linux run. All 55 checks passed, including the byte name collision and the injected database failure after a successful folder creation. macOS passed 43 with twelve skips.
  - The integration check found overlapping imports and tests with T707 in the window test file. Requested a small change to keep both groups intact.
- 2026-12-23T10:21Z Relocated the same five tests and their import in c851ff5d7. The merge-tree check against def540fd8 is clean at tree 72e4c446e. macOS window checks passed 17 with three Linux skips. Rechecking the moved group against the same existing native build.
- 2026-12-23T10:21Z Verified c851ff5d7 against the dialog work in def540fd8. Production files match a462d728d and the merged window test retains every line from both changes. The focused rerun passed all 20 on arm64 Linux. macOS passed 17 and skipped three Linux checks.
  - Requested a joint check with T716. The live design stays on generated rows until the owner settles the interaction.
- 2026-12-23T10:21Z blocked: Reviewed c851ff5d7. Awaiting both hosted Linux checks in a joint run with Kit. T717 proceeds independently.
- 2026-12-23T10:21Z All 20 focused window tests passed on Linux arm64 at c851ff5d7 with no skips against the reused T703 module.
- 2026-12-23T10:22Z Published the signed joint branch kit/t715-files-folders at 8b601d791 for Kit. The combined change merges cleanly with main and separately with the pending Files reader, Open Once and Preview changes.
- 2026-12-23T10:24Z Kit started workflow 51308578790 on 6778469aa. Verified that 8b601d791 is in its history, the entire Files tree matches 35bb00901 and the lockfile is unchanged. Check with Kit at 11:08 UTC if still pending.
- 2026-12-23T11:08Z The 11:07 UTC reading of 51308578790 confirmed the head 6778469aa. Both builds, macOS and the required arm64 checks passed. Six x86_64 jobs still running.
- 2026-12-23T11:14Z unblocked: All 19 executed jobs passed at 6778469aa in 51308578790. Both unit logs have 60 Files passes and no skips. Compared every added and removed line with the tested branch before landing at b809c65b1.
- 2026-12-23T11:14Z checked: Review and land the nonvisual change after the Linux checks on both architectures.
- 2026-12-23T11:14Z done

## Result

Landed on main as b809c65b1. The requesting window saves the new selection after a successful rename or folder creation. Later navigation and selection changes take priority. The interactive design continues in T634.
