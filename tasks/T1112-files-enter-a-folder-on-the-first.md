---
id: T1112
title: Files — Enter a folder on the first assistive Open action
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-24T05:06Z
parent: T1105
---

## Goal

The real AT-SPI client received success for Open while a document was selected, but Files stayed in Home. Reproduce the interaction with the browser and its actual state. Keep navigation and Back history consistent when a single action both selects and opens the folder.

Keep the stale visit and selection checks for desktop requests and chooser callbacks. Leave the approved layout, portal, and document opening unchanged.

## Done when

- [x] Reproduce the missed first Open. Cover an unselected folder, an already selected folder, Back, and changing selection or location after capturing a callback. Verify the file remains selectable without an Open action.
- [x] Review the fix with the real session and affected checks. Keep retained dialog and desktop callbacks from changing a later visit. Check types and structure.
- [x] On the built app invoke one Open on an unselected folder through AT-SPI, then one Back. Check both Linux targets with Kit and land. Keep spoken or braille verification separate.

## Log

- 2026-12-23T23:31Z started
- 2026-12-23T23:32Z Hosted Linux run gh-51463933150 with the same Files code confirmed two failures when a document was selected. Open selected the new folder and reported success. When already selected, the same folder opened and one Back returned.
- 2026-12-23T23:32Z The row action selects through Table before calling Open in the same turn. The SQLite view already holds the selection when navigation compares its previous snapshot. Reproducing with a generated Home, the real browser and the Table row action.
- 2026-12-23T23:37Z Adapting the local replay to Kit’s real reconciler with a controlled native endpoint. The initial React test renderer only had no way to publish the browser’s active commands. The second run is waiting on the shared Apps lock.
- 2026-12-23T23:38Z Replayed through the live JavaScript Kit reconciler, Files startup, Table action and SQLite with generated data. The first row action changed selected from Readme.txt to Study while path stayed Home. The host and its event delivery were controlled.
- 2026-12-23T23:40Z The new integrated regression fails on the base with Home still open. The browser row selection now keeps the exact state it wrote for its matching Open. One Back returns to Home with Study selected. The initial 30 focused checks passed. Checking retained callbacks and alternate input next.
- 2026-12-23T23:43Z Before the change the real browser stayed in Home after the first Open. Afterward the same event entered Study immediately and one Back restored Study. The Linux replay used real file listings and native entry observations with a controlled event source.
  - The old and new browser both handle an already selected folder, pointer double press and arrow selection. Open stayed unavailable for a file, including a folder replaced by a file. All 31 focused checks passed.
- 2026-12-23T23:43Z checked: Reproduce the missed first Open. Cover an unselected folder, an already selected folder, Back, and changing selection or location after capturing a callback. Verify the file remains selectable without an Open action.
- 2026-12-23T23:45Z The regression alone fails on the original browser with Home still displayed. The patched browser passed all 206 relevant checks, including the 31 focused checks, retained desktop and chooser callbacks and same-turn selection changes.
  - Files types passed and structure passed across 38 source files. Review patch and Linux replay are under build/t1112. The event source was controlled. The built-app AT-SPI run and joint checks remain with Apps.
- 2026-12-23T23:45Z checked: Review the fix with the real session and affected checks. Keep retained dialog and desktop callbacks from changing a later visit. Check types and structure.
- 2026-12-23T23:45Z blocked: Awaiting Apps review before signing. The built-app AT-SPI check, joint Kit verification and landing remain open.
- 2026-12-23T23:46Z Apps reviewed the row guard and started a built Files trial gh-51466578287 on Linux arm64. It checks both changed production source hashes before building on the same tree and modules as T1105. Check by 23:59 UTC if pending.
- 2026-12-23T23:49Z unblocked: Apps approved the reviewed patch after independent replay and a successful built-app AT-SPI check. Signing the four files locally.
- 2026-12-23T23:49Z Signed 2ad095f312d9e99222c1615c05a098e0ff4b5696 on kit/t1112-files-open with parent 54f3f315306985f726a3f1b9fee5b4fe9597e3b4. Git verified the signature and the worktree is clean.
  - All four source hashes and the committed diff match the reviewed patch, SHA-256 4b7cdb1cd073397892a0cb6313e21f97bd81e0ed28430abfd8b2182e2a4e5d8f. No push or workflow.
- 2026-12-23T23:49Z blocked: Waiting for the joint Kit checks on both Linux targets and coordinator landing.
- 2026-12-23T23:49Z Apps replayed the reviewed patch and all 206 relevant checks passed. Built Linux arm64 run gh-51466578287 verified both production source hashes. One public Open entered Study on all three trials, including both previously missed attempts. One Back restored Study each time. Both target checks and landing remain.
- 2026-12-23T23:50Z Verified the signature and compared all four committed files with the reviewed patch. Sent 2ad095f31 to Kit for joint verification with T1098 and T1103.
- 2026-12-24T00:12Z Kit included the Files opening fix alongside T910 in its seventh integration tree. Awaiting the combined Linux run.
- 2026-12-24T02:50Z Verified that 80247b576 in kit/joint-g0 carries the reviewed 2ad095f31 change. Applying the eleven Apps changes to main reproduced every Apps file at 5064ce351. The shared Linux checks are still pending.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 7f5f00aa0 on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: On the built app invoke one Open on an unselected folder through AT-SPI, then one Back. Check both Linux targets with Kit and land. Keep spoken or braille verification separate.
- 2026-12-24T05:06Z done

## Result

An assistive Open enters a folder on the first action even when it was unselected. The arm64 Linux run in T1224 opened it and returned with Back. Kit T1226 tracks a stale spoken row count. Installed checks remain in T1105.
