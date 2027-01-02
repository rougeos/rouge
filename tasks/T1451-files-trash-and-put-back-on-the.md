---
id: T1451
title: Files Trash and Put Back on the installed account
status: done
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-31T22:08Z
parent: T1339
---

## Goal

Follow the main Files controllers through a move to the private Home Trash and a restore on the sealed arm64 test system. T783 covers the mount and T1355 and T1361 check completed moves. Confirm the installed paths agree with those checks.

## Done when

- [x] In one private generated account record the selected item’s identity and contents before Trash and after Put Back. Reopen the reader between steps. Check the name conflict flow with a second generated item occupying the original name. A collision must leave both contents recoverable.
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
- 2026-12-31T21:26Z started
- 2026-12-31T21:26Z OS supplied TEST image 36 from run 53006420722 at 9418578111 on base/fdsdk-next. Verify both artifacts, desktop 85 (08d9aadffa) and the private mounts before testing Put Back. This build has not landed.
- 2026-12-31T21:26Z unblocked
- 2026-12-31T21:29Z Both artifact IDs and SHA-256 values match GitHub’s records for run 53006420722. I prepared separate accounts and matched the two controller bundles at desktop 85. The arm64 clone is waiting for another job sealing the same disk. I’m preparing the x86_64 guest separately.
- 2026-12-31T21:30Z The x86_64 trial started on a hosted runner in 53041477392. It rebuilds the headless controller at 08d9aadffa, checks the bundle against our local digest, then seals TEST image 36 and starts a private clone. Check by 21:47 UTC. The arm64 disk is still being sealed.
- 2026-12-31T21:35Z The matching sealed arm64 disk became available after 476 seconds. The Apps clone is separate. OS’s T783 volume test currently holds all 4096 MB of guest capacity. Our 2048 MB guest will start once there is room.
- 2026-12-31T21:40Z After five minutes the arm64 account migration trial still holds the guest capacity. The hosted x86_64 runner started the command at 21:31 UTC and is still running. No installed Files result yet.
- 2026-12-31T21:42Z Hosted run 53041477392 reproduced the bundle, booted TEST image 36 in 15.5 seconds, checked the desktop pin and hashed the installed app and native module. It stopped before creating the account. The guest and software TPM both stopped.
  - My script waited for the optional developer account service, which starts only with a developer key. Serial TEST guests do not use it. Wait for the account service’s ping instead and use a fresh clone.
- 2026-12-31T21:43Z The new x86_64 trial is 53043031593, still on artifact 18359151282 from TEST image 36. The branch advanced to a5ea963038 for image 37. I compared the runner workflow, VM and sealing tools with 9418578111. Those match. The first attempt took 11 minutes, so check by 22:04 UTC.
- 2026-12-31T21:45Z The arm64 guest has waited nine minutes for room. I asked OS for a short gap between their two migration trials. The base run passed, but on arm64 it only built and linted the image. This is still TEST image 36.
- 2026-12-31T21:45Z The first arm64 trial booted, verified the installed Files and Kit, and created the disposable account. The unprivileged process refused its initial capability check before calling Files. No test items were created. The guest stopped after 29.5 seconds. Identify which field failed on a new clone.
- 2026-12-31T21:50Z A second arm64 clone is ready with the same zero-capability requirement and a diagnostic for the four fields. It has waited four minutes for the Open and Save trial (T2950) to release the Mac’s guest memory. OS separately reports all eight T783 account checks passed on plain arm64. The 16 KiB test is still needed for the Air.
- 2026-12-31T21:53Z Run 53043031593 reached the same preflight on x86_64 after the account service answered. Both earlier guests stopped before any Files call. OS identified the user manager’s inheritable wake alarm bit on an earlier image. The new probe records all four masks and accepts only zero or this single inheritable bit. Permitted, effective and ambient must all be zero.
  - Started 53044216003 on the same TEST image 36. Compare its result with the new arm64 clone after T2950 releases the guest memory. Check by 22:14 UTC.
- 2026-12-31T21:59Z On arm64, the ordinary Put Back and the occupied name both reached the complete report. Inheritable contained only the wake alarm bit. The other three masks were zero. The process then stayed alive until the 60 second service limit and returned 1, so this run does not pass. The guest stopped.
  - I isolated the cause with the exact controller bundle. Import alone left no message port. Calling React’s act once left one. The trial now closes the test renderer’s ports after unmount and lets Node exit naturally. Starting over with a fresh clone.
- 2026-12-31T22:00Z Plain arm64 TEST image 36 passed on a fresh clone. The app restored the escaped name, item and parent identities, data and metadata. A collision on the non-UTF-8 name preserved both files and the record. The offline verifier passed. The driver closed six test ports and exited 0. The guest stopped after 31.1 seconds.
  - The same trial is running on x86_64 in 53045068820. Check by 22:21 UTC. T783 covers the separate 16 KiB image.
- 2026-12-31T22:02Z The earlier x86_64 run 53044216003 also reported both expected outcomes and only the inheritable wake alarm bit, then exceeded the service limit. I verified guest shutdown and excluded the nonzero exit. Run 53045068820 has the same test-port cleanup that allowed arm64 to exit normally.
- 2026-12-31T22:08Z Hosted run 53045068820 passed on x86_64. I checked both installed captures together against the image metadata and pinned controller. Both native hosts differ as expected and the Files app bundles match. Both services exited 0 and both guests stopped.
  - Each recorded two moves, nine record reads and two Put Back calls. The permitted, effective and ambient sets were empty. Only the wake alarm bit was inheritable. I sent both results to OS, Kit and the lead.
- 2026-12-31T22:08Z checked: In one private generated account record the selected item’s identity and contents before Trash and after Put Back. Reopen the reader between steps. Check the name conflict flow with a second generated item occupying the original name. A collision must leave both contents recoverable.
- 2026-12-31T22:08Z done

## Result

Files passed both restore cases on the arm64 and x86_64 TEST images from run 53006420722. Closing the reader and reopening it preserved enough information to put the original back. When a different file took the same name, Files refused to overwrite it and kept the trashed file and record intact.

Each trial used the desktop 85 controller and installed native module in a new disposable account. Both exited cleanly. I verified both guest shutdowns and replayed the checks together.

The window commands are separate in T2885. OS checks migration and 16 KiB pages in T783.
