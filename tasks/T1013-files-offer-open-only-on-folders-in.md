---
id: T1013
title: Files — Offer Open only on folders in Browse Home
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:19Z
parent: T118
---

## Goal

The read-only Files window can select a file but cannot yet open it. Tell assistive technology which rows have an Open action. Keep existing keyboard, pointer and selection behavior in the approved browser. Use T1001 after it lands.

## Done when

- [x] A folder offers Open and enters once. A file remains selectable without the action. Preserve keyboard selection, empty and mixed selections and a row whose kind changes in place.
- [x] Review the app against T1001 on main, run the relevant Linux checks on both targets and land the integration. Track a real screen reader check separately if unavailable.

## Log

- 2026-12-23T20:06Z blocked: Awaiting Kit T1001 on main. Keep the read-only action separate from the Open With and rename designs.
- 2026-12-23T20:19Z unblocked: Kit supplied the tested T1001 candidate 4212d598d. Prepare the Files change against that interface in isolation now. The joint build must contain T1001 before the Files change and both must be on main before closing.
- 2026-12-23T20:19Z The early trial checks the approved read-only browser against the candidate with ordinary files, folders and a change of kind. Keep the design work and actual screen reader verification separate.
- 2026-12-23T20:20Z started
- 2026-12-23T20:21Z FilesTable already checks that Open has exactly one selected directory. Share its row predicate with T1001 Table.isOpenable. Keep the callback guard, selection behavior and command bindings. Checking the candidate in a disposable copy, with the real Kit command registry and table.
- 2026-12-23T20:22Z First arm64 run passed Files types and 18 focused checks. The guest lacks patch, so the four Kit source deltas from 4212d598d were applied to an isolated scratch copy before running the network-isolated suite. Now checking the actual action flags emitted by the table and keyboard selection.
- 2026-12-23T20:22Z The first guest probe read a truncated test copy immediately after an edit. Added SHA-256 checks of both app inputs inside the guest and repeated successfully. The rendered template binds the action to the row field, clear for Work and disabled for file, link and other. The new joint candidate c2c449a1d contains T1001 and the T1015 callback. Rechecking on that exact source.
- 2026-12-23T20:23Z checked: A folder offers Open and enters once. A file remains selectable without the action. Preserve keyboard selection, empty and mixed selections and a row whose kind changes in place.
- 2026-12-23T20:23Z On c2c449a1d with just the two Files changes, Linux arm64 passed scoped types and all 59 checks in filesTable, folderRows, navigation and launches. The registry accepts Open on a folder, leaves a file selectable by arrow, and refuses mixed, missing and empty selections.
  - A separate in-process probe checked the real row template. Only Work offered Open. Double pressing a file selected it. A folder double press and its named action each opened once. Replacing Work by a file under that key disabled Open and a double press no longer entered.
  - No desktop or actual screen reader was used. The Apps-only patch is ready for review. Both-target joint verification and landing T1001 remain open.
- 2026-12-23T20:23Z blocked: Waiting for Apps review, joint Linux checks and T1001 landing.
- 2026-12-23T20:23Z Signed local commit 163f2709e979f414567ab94387bf6a782348b9ab on kit/t1013-folders-open. Verified the SSH signature, parent 273bd1c89 and reviewed two-file diff 1cd881c6254e. Clean worktree, no push.
  - Joint Linux checks on both targets and T1001 landing on main remain open. Real screen reader verification remains separate.
- 2026-12-23T20:23Z blocked: Waiting for joint Linux checks with T1001 and landing on main.
- 2026-12-23T20:23Z Verified 163f2709e against the reviewed two-file patch and checked the signature. Sent it to Kit to include after T1001. The joint candidate c2c449a1d passed the controlled row probe with this change added locally.
- 2026-12-23T20:29Z Checked the Files patch a58cbbcfe against 163f2709e and both resulting files in the joint Kit branch at abc5c8ab6. They match. Awaiting both Linux targets and the landing with T1001.
- 2026-12-23T22:02Z Kit T1037 moves the shared test helpers. After it lands, use checks, driving and reading from kit/tests/lib on the next edit to apps/files/test/check.py. The present imports remain supported.
- 2026-12-23T22:49Z On main, the Files keymap includes Back and Forward and takes their alternate shortcuts from Kit. The arm64 unit job passed the folder-only Open case, and the behaviour run exercised Home, Back, Forward and four byte-name rows. T1001 still needs a live screen reader check.
- 2026-12-23T23:18Z On main in 534df3f04. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 442 Files tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The same 65 Home and lifetime checks passed on each architecture. One macOS-only helper test skipped on each Linux target.
- 2026-12-23T23:18Z checked: Review the app against T1001 on main, run the relevant Linux checks on both targets and land the integration. Track a real screen reader check separately if unavailable.
- 2026-12-23T23:18Z done
- 2026-12-23T23:19Z Kit T1001 has landed. T1105 tracks what a Linux assistive client receives and the separate screen reader check.

## Result

Browse Home offers Open for one selected folder. Documents stay selectable. Verified the behavior on both Linux targets. The live screen reader check remains separate with Kit T1001.
