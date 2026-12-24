---
id: T1349
title: Store — Check the install, update and removal controllers in the disposable image test
status: done
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:40Z
parent: T851
---

## Goal

The image test F14 drives the service directly. T1330 exercises the read-only clients. Use the real Store controller and Kit client for one full sequence with the local F14 source and test app on a disposable system.

Prepare a reproducible offline rehearsal first. Arrange the two builds and verification with OS T1335. Keep this separate from T1330, real accounts, app permissions and design review.

## Done when

- [x] From the ninth build reproduce one Install, one Update and one Remove with generated F14 replies and the actual controller. Check the intended build, installation identities, results and fresh inventory. Refuse a wrong source, app, build, stale job, incomplete evidence or timeout before treating the trial as successful.
- [x] Agree on an isolated guest entry point and its build inputs with OS. Repeat the offline checks, review the exact code and hand off the bounded test for the disposable image only. Report the actual architectures and results separately from the service test and any window checks.

## Log

- 2026-12-24T08:57Z started
- 2026-12-24T08:58Z OS confirmed F14 currently sends requests directly. The added check will run as the test account on the TEST image with the same build of Kit and the Store.
  - The driver supplies the first commit at launch and the second on standard input after it sees a successful install. The test is limited to 120 seconds. It uses the packages already in the image build.
- 2026-12-24T09:00Z Agreed on the two-build handoff for F14. The guest supplies the first commit on entry and the second on stdin after the Store confirms installation. Preparing the test with Kit’s nonvisual React root and the pinned packages.
- 2026-12-24T09:02Z The guest entry bundles offline with the pinned esbuild 0.28.2 and node-modules.mjs. Its only third-party inputs are React, react-reconciler and scheduler. No native window or additional test package is needed.
- 2026-12-24T09:03Z The mounted Store and Kit client reached three matching personal jobs both when Watch finished before each reply and when it finished afterward. Both runs used one Install, Update and Remove, one followed Watch, one Refresh, six Lists, four Access and two Looks.
  - Wrong builds, a changed installation, an old receipt, duplicate rows, stale update metadata and a silent Watch were all refused. These are disposable socket results only.
- 2026-12-24T09:04Z checked: From the ninth build reproduce one Install, one Update and one Remove with generated F14 replies and the actual controller. Check the intended build, installation identities, results and fresh inventory. Refuse a wrong source, app, build, stale job, incomplete evidence or timeout before treating the trial as successful.
- 2026-12-24T09:04Z A clean archive of the ninth build with the single test entry passed 25 generated Unix socket cases and rejected missing arguments. A fresh Look reporting the second commit could not enable Update without a current List. A stale List after Refresh stopped the trial too.
  - The script sends ready-for-second-build only after a matching Install receipt, Watch completion and fresh account reading. The coordinator has the guest command and the review patch. No installed image or display was used.
- 2026-12-24T09:07Z Reviewed the single file and repeated all 25 generated socket cases and the argument refusal from the reviewed patch. Both receipt orders matched. An obsolete offer and a refreshed list without an update stopped before Update.
  - The image build workspace linked 31 local packages and seven pinned tools. The 229,889 byte bundle included only React, the reconciler and scheduler as third-party modules. The two separately bundled copies matched byte for byte.
- 2026-12-24T09:08Z Signed the reviewed test alone as af175e8a1. It stays outside the regular unit suite and the signed-in session. OS T1335 owns the disposable guest and the independently read repository commits.
- 2026-12-24T09:08Z blocked: The reviewed controller test is ready for OS T1335. The disposable guest must still try it on both architectures.
- 2026-12-24T09:08Z Main 246585f2b matches the signed test exactly. I compared the Apps, Kit and desktop trees and the lock file with 175e31b88. The only change is the new test. Sent the pin, entry and bundle measurements to OS and notified Kit.
- 2026-12-24T09:21Z OS confirmed T1335 will pin 246585f2b and include this controller test.
- 2026-12-24T10:19Z OS is taking 076c9059f directly in T1335 after landing T1321. That tree includes the seven latest Store and Files changes and still has the installed test from 246585f2b.
- 2026-12-24T10:27Z T1330 passed on both installed architectures. It was read only. The writable trial is in 51564225700 at 0f501fc3e.
- 2026-12-24T10:29Z Read the guest script on 0f501fc3e. It publishes two commits of one disposable test app. The guest also checks the first build starts, requires a matching final record of three jobs and verifies the test app has gone. This is separate from the empty-account T1330 result.
- 2026-12-24T10:58Z The two OS images in 51564225700 are both in Build. The products job is waiting on image outputs. No guest install outcome is available yet.
- 2026-12-24T11:10Z At 11:08 the arm64 image finished in 51564225700. The x86_64 image was still building. Its products job was waiting for the image. The installed Store test has not reported yet.
- 2026-12-24T11:17Z Both images built in 51564225700. Job 159396236487 runs accounts O and FP on x86_64. F14 checks the Store in FP. T1415 covers the separate arm64 result. The guest driver at 0f501fc3e includes the 48 lines absent from main.
- 2026-12-24T11:30Z T1415 passed on the arm64 TEST image from run 51564225700. The 230,751-byte controller matched the rebuild from 076c9059f. The test app printed build 1. Install, Update and Remove reported three jobs. Both inventories ended empty, with no fallback uninstall. The Store window and x86_64 remain separate.
- 2026-12-24T11:33Z The x86_64 accounts O job was in its test step at 11:31 UTC. Its normal duration is 24.4 minutes from about 11:14. Follow up once at 11:48 if there is still no result.
- 2026-12-24T11:40Z unblocked
- 2026-12-24T11:40Z I checked 51564225700 on 0f501fc3e. The x86_64 accounts job 159396236487 passed F14 at 11:36 UTC. All 61 checks ran and none failed. The printed detail stops at 14,000 characters.
  - The driver requires the first build to start, a matching receipt for three jobs and an empty app lookup before fallback cleanup. The Store tree at the guest pin 076c9059f matches main.
- 2026-12-24T11:40Z checked: Agree on an isolated guest entry point and its build inputs with OS. Repeat the offline checks, review the exact code and hand off the bounded test for the disposable image only. Report the actual architectures and results separately from the service test and any window checks.
- 2026-12-24T11:40Z done

## Result

The Store controller test landed in 246585f2b. It installed the first build, updated to the second and removed the app on both architectures. T1415 covered a fresh arm64 guest and F14 covered x86_64.

OS T1335 owns landing the guest driver. No Store window or production account was involved.
