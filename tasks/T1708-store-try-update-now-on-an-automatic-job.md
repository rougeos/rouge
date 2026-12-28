---
id: T1708
title: Store — Try Update Now on an automatic job in a disposable account
status: done
owner: Store updates agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:35Z
parent: T1338
---

## Goal

T1338 lets a person take over a running update. T1332 and the controller tests used generated replies. Check what the existing system reports to Store when this happens. T1642 separately covers when automatic updates should start.

Use only a disposable TEST copy, an isolated test account, local generated apps and the supported app service. Keep the policy, scheduler, service and desktop unchanged.

## Done when

- [x] Trace one automatic group in the test account, then ask for Update Now through the Store controller. Compare group identity and job counts, whether cancellation becomes available and how the final results appear across two readers.
- [x] Check that only a matching manual request can be canceled. If the update wins the race or the test image cannot start the automatic group, record that gap and check the ordinary request independently.
- [x] Record exact app, Kit and system inputs. Distinguish a controller in the guest from a packaged app. Keep a replay and stop the guest.

## Log

- 2026-12-26T15:25Z started: Checking the automatic group trigger and supported manual fallback on an isolated arm64 TEST clone. Files has the guest slot first.
- 2026-12-26T15:27Z The TEST image checks automatically 120 seconds after starting the account service. It skips a known metered connection, an off setting or a round already recorded that day. I will wait for its normal first check and leave all three conditions unchanged.
  - Preparing the two-reader controller now. T1706 goes first in the guest slot. This clone will use the same sealed build 51953769831 and its own local signed fixture.
- 2026-12-26T15:30Z The isolated driver is ready for preparation. It uses the approved guest-only test repository fixture. Update Now will run only on a live automatic group. A later manual request tests cancellation on its own receipt.
  - The shared lock is still with T1706. The first preparation wait timed out at 45 seconds without starting a guest.
- 2026-12-26T15:31Z T1706 confirmed shutdown and release at 15:30 UTC. Memory pressure normal and 309 GiB free. Verified all 61 tracked bundle inputs against c30e23e28. The Kit service code matches image pin 013dce3f2.
  - Starting the private clone. The owner of the update action and two subscriber hooks share one real Watch. Only the generated app can be installed, and there are no settings writes.
- 2026-12-26T15:32Z The clone started on the verified sealed image after a 20 s wait for a shared slot. The guest reports arm64, Kit 013dce3f2 and Node 26.15.0. The headless driver runs the real Store controllers on Kit service connections.
  - The test account starts its service normally. The 120 s initial scheduler delay is part of the measurement.
- 2026-12-26T15:34Z The installed service started an automatic group during preparation. Store sent UpdateAll once for Update Now. The receipt matched the original group in 9.754 ms. On the next controller commit the group was still automatic and Cancel stayed unavailable. It became available only when Watch showed that group as personal.
  - One child updated the sole generated app to build 2. The group and child both ended changed without restart. The retained Cancel action sent nothing during a new manual group. The current action canceled only that new group. Both readers agreed on all four final jobs.
- 2026-12-26T15:34Z checked: Trace one automatic group in the test account, then ask for Update Now through the Store controller. Compare group identity and job counts, whether cancellation becomes available and how the final results appear across two readers.
- 2026-12-26T15:34Z checked: Check that only a matching manual request can be canceled. If the update wins the race or the test image cannot start the automatic group, record that gap and check the ordinary request independently.
- 2026-12-26T15:35Z Both subscribers saw the same 12 distinct states through one shared Watch. The final independent List and Flatpak reads found one installation at build 2 with no pending update. The automatic preference remained on. All Store connections closed.
  - The clone stopped at 15:34 UTC and released both locks. Independent status confirmed stopped with neither PID file. The offline replay checked inputs, group identities, cancellation and cleanup. This was a guest controller on arm64. Packaged UI, x86_64 and the separate idle policy remain outside this trial.
- 2026-12-26T15:35Z checked: Record exact app, Kit and system inputs. Distinguish a controller in the guest from a packaged app. Keep a replay and stop the guest.
- 2026-12-26T15:35Z The coordinator replay checked the driver hashes, two published versions, one group adopted in place, one separate cancellation and the same 12 states for both readers. Only one test app was installed. The automatic preference stayed on.
- 2026-12-26T15:35Z done

## Result

Update Now took over the same group in 9.754 ms on the arm64 TEST guest. Watch confirmed the change before Cancel became available. Both readers saw one update to build 2. A stale Cancel sent nothing during a later manual update.
This used the Store controllers and a generated app on the installed service. The packaged window, x86_64 and the new idle policy remain separate checks.
