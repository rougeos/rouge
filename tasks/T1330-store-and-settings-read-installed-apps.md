---
id: T1330
title: Store and Settings — Read installed apps and listen for updates on the new image
status: done
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:31Z
parent: T1274
---

## Goal

OS has landed the app service in 2efe2b965. Turn the T1274 rehearsal into a small read-only check of the Store inventory, Store jobs and Settings automatic updates. Use the service and controllers that are going into the combined Kit build. Keep the original T931 probe for the previous image.

The check is for the disposable test account only. Never start a job, change a setting, select a real app or reveal app names, identifiers, account details or service replies.

## Done when

- [x] Prepare a bounded offline bundle and a single run command for the image operator. Limit the client to List and Watch. Check it against the OS examples, a quiet account, changed readings, interrupted connections and service absence. Verify that failures and timeouts cannot pass.
- [x] Review the exact combined sources and the allowed calls before the first installed check. Report each tested image and architecture, observed coverage and limits. Coordinate the test account with OS. Keep app windows, settings writes and installs separate.

## Log

- 2026-12-24T08:06Z started
- 2026-12-24T08:07Z Pinned the combined Store and Settings at 70df137b5, including the corrected Kit T1254 at 5710bff08. Recorded service replies come from OS 2efe2b965.
  - The check will use one List with no selection and one followed Watch per app. A second snapshot on each stream checks the heartbeat on a quiet account.
- 2026-12-24T08:10Z The first bundled replay passed four positive and sixteen negative cases using only isolated sockets. All 54 connections closed. A missing second Watch timed out after the real 30-second wait.
  - Thirty-three controls rejected other methods, arguments, additional calls or invalid frames before a send. No installed account or image has been used.
- 2026-12-24T08:11Z Final offline bundle on the combined revision passed five matches and seventeen deliberate failures. All sixty fixture connections closed. The actual ten-second List and thirty-second Watch timeout paths both returned nonzero.
  - One account app with an image copy and a separate image app counted as two. Three snapshots ended with zero jobs and updates on in both consumers.
  - The operator command, checksum, source pins and results are ready for coordinator review. Neither installed architecture has been exercised.
- 2026-12-24T08:11Z checked: Prepare a bounded offline bundle and a single run command for the image operator. Limit the client to List and Watch. Check it against the OS examples, a quiet account, changed readings, interrupted connections and service absence. Verify that failures and timeouts cannot pass.
- 2026-12-24T08:15Z I reviewed the source pins and the checks at both the method and socket. The rebuild matched byte for byte. Repeated five matches and 17 expected failures, including silent List and Watch. All 60 sockets closed and 33 invalid calls were blocked.
  - Requested a disposable session with OS for the first image that includes 2efe2b965. This checks the app controllers outside an app sandbox. T931 stays available for the prior service.
- 2026-12-24T08:15Z blocked: Awaiting an image with T516 and a disposable test session. Both installed targets are open.
- 2026-12-24T08:21Z Repeated the complete check from 424c7cddf, the commit Kit pushed for both architectures. It produced the same bundle byte for byte and passed all the same controls. OS has the command and checksum.
- 2026-12-24T08:26Z OS is taking the disposable x86_64 session under T1334 once the image from run 51541895231 is published. No installed result yet.
- 2026-12-24T09:13Z During a T1352 rerun, two readers saw different values momentarily as a setting changed. The probe refused the result. T1352 is checking the difference between a brief lag and sustained disagreement. Keep the current quiet-account trial and treat a disagreement as inconclusive.
- 2026-12-24T09:19Z The original comparison could reject briefly different values and count an additional reading during cleanup. The new version freezes the counts when it decides and starts the existing 120 ms interval over on a changed value. Identical heartbeats do not extend it.
  - I rebuilt the corrected comparison at 246585f2b with both app manifests. It matched the tested 334,725 byte bundle. Same one List, two Watches, call guard and deadline. Sent OS the revised checksum and delivery instructions.
- 2026-12-24T09:21Z OS accepted the revised probe for the first disposable session in T1334. No live test had started.
- 2026-12-24T09:26Z OS confirmed publication of the image at 2efe2b965, including the installer service. The read-only check in T1334 awaits the lab on that image.
- 2026-12-24T09:28Z OS T1334 ran the corrected bundle once on x86_64 image 1.20261224.4875 and removed it and its output. Exit zero. Four account apps, no image copies, no jobs or groups, zero failures and zero unknown readings.
  - One List and two Watch calls gave two snapshots per reader. Store and Settings both reported automatic updates on. This covers the quiet disposable account, outside a sandbox, without launching a window or writing anything.
- 2026-12-24T09:28Z blocked: The x86_64 image comparison passed. Arranging the corresponding isolated arm64 check.
- 2026-12-24T09:29Z OS arranged the arm64 run in the T1321 session before its first installation. Sharing that disposable guest avoids a second VM on the same Mac.
- 2026-12-24T09:29Z blocked: Awaiting the aggregate reply from the T1321 arm64 test. The x86_64 trial passed.
- 2026-12-24T09:30Z The current arm64 guest is too old to exercise this service. OS will use the new T1321 image from 51550371743 at 035b7643b once available. It needs about 20 minutes for the download and disk, then a shared VM slot.
- 2026-12-24T09:43Z OS T1347 now seals each image once. After that, another guest can be cloned in about a second. The first download and seal for T1321 are still needed. The generated T1366 comparison on Linux arm64 and Mac also confirmed that separate Watch subscriptions can briefly show different values.
- 2026-12-24T10:19Z OS confirmed 51550371743 passed on 035b7643b and landed T1321 at 0fe9d63bd. The installed arm64 read-only trial still needs the guest run with that artifact. This is independent of the writable T1349 image test.
- 2026-12-24T10:23Z The arm64 operator ran the same bundle before the first installation on the T1321 test image from 51550371743 at 035b7643b. Its checksum matches my reviewed copy. Exit zero with an empty inventory.
  - One List and two Watches gave two snapshots per reader. Both reported automatic updates on, with zero jobs, groups, failures or unknowns. This checks the empty case. The earlier x86_64 account covered four installed apps.
- 2026-12-24T10:23Z checked: Review the exact combined sources and the allowed calls before the first installed check. Report each tested image and architecture, observed coverage and limits. Coordinate the test account with OS. Keep app windows, settings writes and installs separate.
- 2026-12-24T10:23Z done
- 2026-12-24T10:31Z The arm64 operator confirmed removal of the temporary bundle along with the disposable machine. The local sources and replay remain available.

## Result

The read-only Store and Settings comparison passed in both test accounts. No windows opened, no settings changed and no jobs started. T1349 covers the installed application path.
