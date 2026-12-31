---
id: T1451
title: Files Trash and Put Back on the installed account
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-31T18:40Z
blocked: Waiting for a published test image with T783 on arm64 and x86_64. Use the Files and Kit revision shipped in that image and verify both guests stopped.
parent: T1339
---

## Goal

Follow the main Files controllers through a move to the private Home Trash and a restore on the sealed arm64 test system. T783 covers the mount and T1355 and T1361 check completed moves. Confirm the installed paths agree with those checks.

## Done when

- [ ] In one private generated account record the selected item’s identity and contents before Trash and after Put Back. Reopen the reader between steps. Check the name conflict flow with a second generated item occupying the original name. A collision must leave both contents recoverable.
- [x] Use only generated items on a fresh disposable test clone. No real data, emptying Trash, privileged calls, grants or windows. Report the first missing support, verify shutdown, keep the replay and limits.

## Log

- 2026-12-24T12:46Z started
- 2026-12-24T12:47Z The sealed image contains the first half of T783. It recognizes the second layout, but the OS plan still calls for fresh accounts to have the first layout pending a rollback-compatible release.
  - Preparing the stock Files lookup with the installed native calls. The trial will stop at a missing layout, recheck the untouched item after reopening, and leave the restore and conflict path ready for an image that provisions Trash.
- 2026-12-24T12:49Z The 69 tracked bundle inputs match 6f1f9640f. The filesystem package, core and Node host match the sealed Kit revision. A local in-memory mount checked the selection controller.
  - T1450 verified its guest stopped. Preflight found 58 GiB free and normal pressure. Starting one restricted arm64 guest with the stock layout and an unprivileged Files process.
- 2026-12-24T12:50Z The private volume root was absent on the fresh arm64 account. The mounted Files command returned noTrash with no Undo. After reopening the reader, the name, parent and item identities, contents, mode, size and modification time were unchanged. The original selection was also preserved.
  - All four installed native functions were present. There were two identity queries and no move, metadata or restore calls. No substitute or account-layout change. Shutdown was independently confirmed after one 29 s run.
  - Offline check and limits are in build/t1451/README.md. The real Put Back and occupied-name paths remain untested on this image.
- 2026-12-24T12:50Z checked: Use only generated items on a fresh disposable test clone. No real data, emptying Trash, privileged calls, grants or windows. Report the first missing support, verify shutdown, keep the replay and limits.
- 2026-12-24T12:50Z blocked: Waiting for the second half of OS T783 to provision the private volume on a published test image. The stock first-layout account cannot exercise Put Back or an occupied destination.
- 2026-12-24T12:51Z I verified the complete manifest and replayed the identity and content checks. The expected private root was absent on the stock layout of 0f501fc3e. The controller reported noTrash, retained the selection and made no move. Leave Put Back and the conflict trial open for T783 part two.
- 2026-12-31T07:19Z The Air report makes the private account volume a priority again. T2885 covers the Files controls. Asked OS for T783 timing for fresh and existing accounts.
- 2026-12-31T09:24Z unblocked: The local OS change is ready for review. Refresh the installed Files check for the updated Kit calls before the test image arrives.
- 2026-12-31T09:24Z started: Prepare the installed Trash and Put Back check for the image’s own Files and Kit on both processors. Keep the old noTrash evidence intact and leave the VM off until T783 reaches a test image.
- 2026-12-31T09:26Z The current Kit calls pass two more arguments to move and restore. Files also changed how it reads folders and saves windows.
  - The earlier check accepted the expected missing mount. Keep that capture intact and require the real mount, both Trash folders and a matching Home view before creating anything in this trial.
- 2026-12-31T09:26Z I rechecked all 21 hashes and the offline result from the earlier account. Its missing private mount led to noTrash. The item and selection were preserved, but neither the move nor Put Back ran.
  - OS’s new T783 trial checks renames through the private mount. The installed Files check still has to verify that the Trash record refers to the original folder and file after closing and reopening the reader.
- 2026-12-31T09:29Z Prepared a recipe that takes the exact public OS commit and processor. It requires T783 provisioning and one revision for Files, the launcher and the native host.
  - The bundle will use the sources at that pin. No bundle or guest was started.
- 2026-12-31T09:31Z The guest driver checks the installed host and Files package, two writable btrfs mounts and a fresh, unprivileged account before making any files.
  - Each move uses the selection controller. A new reader recovers the target from its record. A third reader must confirm either a clean restore or an unchanged occupant, payload and record.
- 2026-12-31T09:34Z Prepared the driver, recipe and offline check under build/t1451-next. Node and Python syntax checks passed under the Apps lock with normal memory pressure. Checked the imported interfaces against c17a633701.
  - That OS revision lacks T783 provisioning. No bundle, guest or simulated run. Both installed captures and independent shutdown checks remain with the coordinator.
- 2026-12-31T09:34Z assigned: apps-coordinator
- 2026-12-31T09:34Z I read the driver and offline checks, compared the mount paths with the T783 trial and checked the scripts, dependency versions and source paths against the desktop 85 candidate.
  - The check requires an empty Trash and a disposable account. Successful Put Back must leave no record. A name conflict must preserve the occupant, the item in Trash and its record. Neither case has run on an installed image yet.
- 2026-12-31T09:34Z blocked: Waiting for a published test image with T783 on arm64 and x86_64. Use the Files and Kit revision shipped in that image and verify both guests stopped.
- 2026-12-31T13:51Z OS will verify new accounts, migration and rollback. Apps will run the controller on each published TEST image for 36, using its actual pin. OS reports the build has yet to start and will send the commit, run and artifacts. At the planned desktop pin 08d9aadffa there are no window commands for Trash.
- 2026-12-31T13:54Z Read the T783 note and checked the image 36 working branch at 5c599e0260. The driver recognizes the new account layout. Files, the launcher and the native host all point to 08d9aadffa, and the build dependencies match.
  - This was a source check. Recheck the public artifact revision before preparing either guest.
- 2026-12-31T17:16Z OS started image 36 run 53006420722 at 9418578111. I verified the published source contains the T783 account layout. Files, the launcher and the native host all pin 08d9aadffa. All 14 required controller inputs are present and six package versions match the lock file.
  - This checks the build inputs only. Wait for the two TEST artifacts, verify each installed revision independently and use a separate disposable account on each processor.
- 2026-12-31T18:40Z OS reports that image 36 lost its build cache before run 53006420722. Rebuilding Node alone took 75 minutes. The earliest estimate for both TEST artifacts is now about 21:30 UTC. I verified that the cache cleanup fix 9af2082980 is on main.
  - Wait for OS to send the actual artifacts and revisions before preparing either disposable account. A restarted job could change the run number.
