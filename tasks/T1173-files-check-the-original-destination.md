---
id: T1173
title: Files — Check the original destination before queuing a copy or move
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T797
---

## Goal

T1168 reproduced both files going to a different folder when a local caller used only the confirmed name. Connect the local folder chooser to the existing transfer preparation. Carry the actual folder choice across the wait. Before accepting the job, compare the identity of the open destination with that choice.

Keep the desktop dialog answer unchanged. The browser stays read-only until the transfer controls are approved and can handle Quit. Use generated files only.

## Done when

- [x] A confirmed destination starts one group for the exact source entries. Changing the destination during confirmation, after confirmation or before queue admission never starts work in a replacement folder. Cover a missing identity and byte names.
- [x] Canceling a request or retiring the source before admission starts no job. Repeated confirmation cannot duplicate the group. Already queued operations outlive the view. Check both copy and move with focused controller and filesystem coverage.
- [x] Review the patch, confirm Linux results on both targets and land the change. Keep the visible commands and window verification with the design tasks.

## Log

- 2026-12-24T02:02Z started
- 2026-12-24T02:03Z T1168 also reproduced the wrong destination with a retained listing and delayed notifications. Compare the chosen folder itself before accepting the group. Existing confirmation and cancellation remain independent of the desktop transport.
- 2026-12-24T02:03Z Preparing a separate Linux arm64 replay using the existing generated Home cases from T1168. It will check the public transfer call and the identity at admission, including delayed watch events. The original diagnostic files remain unchanged.
- 2026-12-24T02:03Z T1168 confirmed the destination listing alone can belong to the wrong folder. The local chooser will capture a private copy of the selected identity and only prepare a transfer after the dialog confirms. The final comparison belongs beside the already-open target proof. The desktop protocol stays unchanged.
- 2026-12-24T02:07Z Independent Linux arm64 replay reached the original T1168 wrong-folder cases. With delayed notifications, the open folder and choice had different identities. Both copy and move returned staleListing and left both sources intact.
  - Prompt events also prevented admission during the ancestor switch. The chooser remained open, so the first replay expected the refusal too late in those two cases. Checking both safe outcomes separately.
- 2026-12-24T02:07Z The local request now holds the destination listing to admission and compares the opened target with a copy of the selected folder identity. Missing evidence returns unsupported.
  - Files types passed. Four focused Mac test files passed 132 checks, with 52 skipped. The independent Linux replay found zero admissions on a changed target for copies and moves.
- 2026-12-24T02:09Z All three shared Linux slots stayed occupied through the 98-second limit for the follow-up. Queued one more bounded run with distinct checks for a refreshed pending request and a confirmed but refused transfer.
- 2026-12-24T02:09Z Reviewed how the local request passes the confirmed identity into the opened directory check and the queue binding. The native replay used the same two source files. Requested an immediate release of the temporary listing when a caller leaves during a slow read. The underlying read may still be in use by another window.
- 2026-12-24T02:10Z During the target read, canceling the source now immediately drops the temporary destination subscription. The shared read can still finish. The paused-read regression checks exactly one release both before and after it settles.
  - The first local Linux attempt timed out waiting 95 seconds for a shared slot. The independent replay has the updated sources.
- 2026-12-24T02:10Z The second wait ended before a slot opened when the cancellation cleanup became ready. Retrying with the current files and checking that cancel releases the temporary subscription immediately, before destination preparation returns.
- 2026-12-24T02:10Z The final four-file change passed Files types, whitespace checks and all 132 runnable Mac checks, including the paused-read release check. 52 platform-dependent cases were skipped. The refreshed native replay is queued separately.
- 2026-12-24T02:11Z Reviewed and signed 2f03ab211 on b94bf98f0. The signature verified, the diff matched the reviewed four files, and the branch was clean. Sent it to Kit for the next combined run after T1144.
  - The paused-read regression releases the subscription exactly once, immediately on cancellation. No desktop dialog fields or browser commands changed.
- 2026-12-24T02:11Z Kit confirmed the signed patch is included after T1144 in the next shared build. Both Linux targets will check it there.
- 2026-12-24T02:12Z Independent Linux arm64 replay on final fileRequests 0f89b4dbf and folderCache b31f758d0 passed all 64 cases in 1.54 s once a shared slot opened. Both operations released the subscription immediately on cancellation and preserved already admitted work after the caller closed.
  - Prompt ancestor events refreshed the still-open chooser. A second confirmation on the old selection did nothing, then the trial canceled. With 12 callbacks held back, each chooser confirmed but the opened folder differed and admission returned staleListing.
  - Neither path admitted a group or changed a file. The earlier bounded command timed out during the move cases, then the full replay finished. No real windows or desktop transport. Browser lifetime and missing evidence were controlled.
- 2026-12-24T02:12Z Repeated all 64 Linux arm64 cases on the signed files in 1.83 seconds. Each run admitted 12 groups with one call per file and matched the chosen directory in every group. The other 52 cases made no copy or move calls. All temporary subscriptions were released.
  - The focused Linux tests passed 19 of 19. The signed version in Kit at baddffb8e has the same patch and an identical Files tree. The replay used generated files and controlled browser events.
- 2026-12-24T02:12Z checked: A confirmed destination starts one group for the exact source entries. Changing the destination during confirmation, after confirmation or before queue admission never starts work in a replacement folder. Cover a missing identity and byte names.
- 2026-12-24T02:12Z checked: Canceling a request or retiring the source before admission starts no job. Repeated confirmation cannot duplicate the group. Already queued operations outlive the view. Check both copy and move with focused controller and filesystem coverage.
- 2026-12-24T02:12Z blocked: Awaiting the shared Kit checks on both Linux targets and landing. Visible commands and real windows remain with T797 and T856.
- 2026-12-24T02:13Z The final Linux arm64 controlled tests passed 19/19 in 591 ms. The independent replay passed 64/64 with the same two production sources.
  - With prompt notifications the chooser stayed active. With delayed notifications, both operations rejected the changed folder at admission. Both released the temporary subscription while the canceled read was paused. Review and Linux x86_64 remain.
- 2026-12-24T02:13Z checked: A confirmed destination starts one group for the exact source entries. Changing the destination during confirmation, after confirmation or before queue admission never starts work in a replacement folder. Cover a missing identity and byte names.
- 2026-12-24T02:13Z checked: Canceling a request or retiring the source before admission starts no job. Repeated confirmation cannot duplicate the group. Already queued operations outlive the view. Check both copy and move with focused controller and filesystem coverage.
- 2026-12-24T02:50Z Verified that baddffb8e in kit/joint-g0 carries the reviewed 2f03ab211 change. Applying the eleven Apps changes to main reproduced every Apps file at 5064ce351. The shared Linux checks are still pending.
- 2026-12-24T03:56Z A Linux arm64 run on another branch failed before the move could start. In job 159153506000 the replacement folder did not have a readable listing. Both copy and move cases passed twice in our arm64 runs.
  - T1212 will control the order of the watcher read and the new directory. The failure at the listing check does not show that a move went to the wrong folder.
- 2026-12-24T04:03Z T1212 reproduced ENOENT during replacement for both copy and move. The revised cache passed all 100 hosted arm64 cases in 51505390914. The check that rejects a different destination remains intact.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 4b0f87b86 on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Review the patch, confirm Linux results on both targets and land the change. Keep the visible commands and window verification with the design tasks.
- 2026-12-24T05:06Z done

## Result

A local folder choice now reaches the queue with the original destination identity. Replacing the destination before confirmation, ending the source visit or canceling before admission starts no jobs.

T797 and T856 cover the visible commands and windows.
