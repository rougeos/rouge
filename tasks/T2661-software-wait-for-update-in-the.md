---
id: T2661
title: Software — Wait for Update in the installed controller test
status: done
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-30T11:44Z
parent: T851
---

## Goal

OS saw the Software image trial fail once during T770. After Refresh the inventory can already show the new build while the service watch still reports the previous catalog. Software waits to offer Update until both agree.

Have the disposable F14 trial wait for that action before pressing it once. Keep its deadline, build checks, installation identity and job checks intact. Leave the production controller unchanged.

## Done when

- [x] Reproduce the early press with a delayed watch. Show that the trial completes once the new mark arrives, and that a stale reading cannot start an update.
- [x] Check the normal ordering and the changed ordering, hand the fix to Kit and OS for the joint build and verify the installed F14 result on both architectures.

## Log

- 2026-12-29T22:37Z started
- 2026-12-29T22:37Z Comparing the F14 trial with Software’s action checks and the T1349 service replay. OS saw List lead Watch by up to a second after Refresh.
- 2026-12-29T22:38Z Reproduced the failure with the current F14 bundle at 9f4597aa2b on a private test socket. List carried the new catalog mark after Refresh. I held the matching Watch reply back for one second.
  - The trial refused at Update with one Install and zero Update calls, after the second Look and Access. The production controller correctly withheld the action.
- 2026-12-29T22:39Z The test now waits inside the existing bounded read for a current catalog and the Update action. It checks the source, build, installation identity, access and update flag on each pass. No added service call, repeat press or production change.
  - The private socket replay passed all 28 cases. With Watch a second behind, Update ran once at 1,015 ms, then Remove ran once. With Watch first, Update ran once at 37 ms. Both completed three distinct jobs. A permanently stale Watch timed out with zero Update calls under a shortened test clock. The actual guest deadline remains 120 seconds.
- 2026-12-29T22:39Z checked: Reproduce the early press with a delayed watch. Show that the trial completes once the new mark arrives, and that a stale reading cannot start an update.
- 2026-12-29T22:39Z Pushed 9256cf1668 on kit/t2661-store-update. Asked Kit to include it in the joint build and OS to identify the first F14 runs containing it. The test guest still expects one Install, one Update, one Remove and three jobs.
- 2026-12-29T22:40Z Kit joined the fix in kit/joint-77 at 958be9d6e6. I compared the Software folder and rebuilt the guest entry from that joint commit. All 28 socket cases passed again. Watch first took 24 ms to Update and Watch delayed by a second took 1,013 ms. The stale case made no Update call.
- 2026-12-29T22:40Z blocked: Waiting for desktop 77 to land and for OS to include it in the installed F14 trial on both Linux architectures. Image 31 is planned with desktop 76.
- 2026-12-29T22:49Z The first desktop 77 runs use 958be9d6e6. The Software tree is unchanged from the replay. F14 remains a separate image check.
- 2026-12-29T23:40Z In the desktop's 77th build (7e3426ed22 on kit/joint-77), whose final runs are going.
- 2026-12-29T23:41Z Compared all of Software between the first and final desktop 77 candidates, 958be9d6e6 and 7e3426ed22. They match. F14 still needs the installed system on both processors.
- 2026-12-30T00:34Z On main with the desktop's 77th (904a450a45).
- 2026-12-30T00:35Z unblocked: Desktop 77 reached main at 904a450a45. Checking the test script and the image 31 pin.
- 2026-12-30T00:35Z The Software tree on main matches the tested change at 9256cf1668. The only change to Software in desktop 77 is the installed test.
  - Image 31 at 9ec3ddf13f pins kit/play to 904a450a45. That element bundles installed.mjs as store.mjs for F14. The guest still checks that build 1 appeared, the result matched and no installation remained.
- 2026-12-30T00:35Z blocked: Waiting for the installed F14 results from image 31 on arm64 and x86_64. Check one install, one update, one removal and three distinct jobs.
- 2026-12-30T10:46Z I read the x86_64 report from the last image 31 branch check, run 52718170975 at 4c1e0d7c8c. F14 passed all 97 checks. Software’s controller took four seconds. The guest required build 1 to launch, one install, one update, one removal, three jobs and no installed copy at the end.
  - The accounts workflow runs only on x86_64. I asked OS for the separate arm64 evidence.
- 2026-12-30T10:46Z blocked: The x86_64 F14 trial passed. Awaiting the corresponding arm64 trial from OS.
- 2026-12-30T10:47Z OS confirmed the accounts run was x86_64 only. I released the VM slot after the launcher comparison. OS will arrange the arm64 accounts check from main run 52733309392.
- 2026-12-30T10:47Z blocked: Waiting for OS to run the accounts test on the arm64 image from 52733309392. The x86_64 run passed.
- 2026-12-30T10:48Z OS assigned T2776 for the whole arm64 F14 test. Its installed result goes here.
- 2026-12-30T10:48Z blocked: Waiting for the installed arm64 report in T2776. The x86_64 run passed.
- 2026-12-30T11:11Z The arm64 disk from run 52700542398 is built. At 11:10 UTC the F14 test had waited five minutes for all 4,096 MB of VM space. The Cosmos engine trial held 3,072 MB. Asked Kit and OS to coordinate the next slot.
- 2026-12-30T11:13Z The Cosmos trial released the VM at 11:12 UTC. F14 has started on arm64. The result is still outstanding.
- 2026-12-30T11:34Z unblocked: The arm64 F14 report is available in T2776’s VM results.
- 2026-12-30T11:34Z I read the F14 row in the arm64 results for image 31 from run 52700542398. All 97 checks passed. The Software controller took 12 seconds. I checked the guest condition against the installed test on main at d00fbb4353. Build 1 launched, one install, one update and one removal completed in three jobs and no copy remained.
  - On x86_64, run 52718170975 passed all 97 checks with the same conditions in four seconds for the controller. This is the installed controller trial. It does not test browsing and pressing the buttons in a real window.
- 2026-12-30T11:34Z checked: Check the normal ordering and the changed ordering, hand the fix to Kit and OS for the joint build and verify the installed F14 result on both architectures.
- 2026-12-30T11:34Z done
- 2026-12-30T11:44Z arm64 result of the installed F14, image 31 (run 52700542398), in a VM on a Mac: F14 pass, 97 of 97 checks.
  - Software's controller check passed: build 1 started, one install, one update, one removal, three distinct jobs, nothing installed at the end. The check took 12 s (4 s on x86_64).
  - F31 and F28 passed too.

## Result

Software’s installed test waits for the Update action. With a delayed catalog notification, it updates once. A stale notification never starts an update.
  - The change landed on main at d00fbb4353. Image 31 passed F14 on arm64 and x86_64. On each, one install, one update and one removal completed in three jobs. Production behavior is unchanged.
