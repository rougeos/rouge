---
id: T1754
title: Files — Wait for pending updates in launch and transfer tests
status: done
owner: Files test agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:26Z
parent: T1517
---

## Goal

Both Linux unit jobs in 51986543703 reported five React updates outside act in the Files launch tests. A test may finish before the result a person would see.

Identify which actions issue the updates. Wait for them in the tests without changing the behavior under test or hiding warnings.

## Done when

- [x] Reproduce the warnings and identify which actions trigger them, including any shared setup or cleanup.
- [x] Repeat the affected tests with no warnings. Keep the checks for window identity, queued opens and transfer results intact.
- [x] Read the Files suite on both Linux architectures. Record the results and remaining warnings.

## Log

- 2026-12-26T18:48Z started
- 2026-12-26T18:48Z Main 4995895dc reproduced the five warnings again in 51990147267. Both arm64 job 160747984219 and x86_64 job 160748317306 reported Root once, Files three times and Session once. Files passed 706 tests on each, with one intentional skip.
- 2026-12-26T18:49Z A clean Mac run reproduced Root on dismissal of the retired restore and Session on the successful transfer retry. Both tests awaited a synchronous act, leaving the next microtask outside it.
  - The three Files warnings depend on timing. Waiting for the real Home watcher to report the new Other folder before issuing Open reproduced all three, via FolderCache.refresh in the close, navigate and session-end cases. No injected watch events or sleeps.
- 2026-12-26T18:49Z checked: Reproduce the warnings and identify which actions trigger them, including any shared setup or cleanup.
- 2026-12-26T18:49Z Private test-only patch keeps every assertion and creates Other before opening Home. The retired activation and retry finish in async act, as in nearby launch and transfer cases.
  - The same watcher control went from five warnings to zero. Ten fresh focused runs passed 50/50 with no act warnings. The complete launch file on macOS passed 74 with 10 skips and no act warnings. React test renderer deprecation notices remain visible. Both Linux readings are pending.
- 2026-12-26T18:49Z checked: Repeat the affected tests with no warnings. Keep the checks for window identity, queued opens and transfer results intact.
- 2026-12-26T18:50Z I verified the change against main at 0ca1889d3. The generated folder watcher reproduced all five warnings before the change and none afterward. Ten further runs passed all 50 cases. The full launch file passed 74 with 10 Linux skips and no act warnings on macOS.
  - Kit has the reviewed patch and the warning text for the thirty-first combined build. No app code changed.
- 2026-12-26T18:50Z blocked: Waiting for Kit’s thirty-first build. Confirm on both architectures that the Files suite still passes and the five warnings are gone.
- 2026-12-26T19:26Z Kit included f600d6d72 in 957cce353 on kit/joint-ii-1. Both unit jobs in 51995198648 were in progress at 19:25 UTC. Read the actual warnings on both when the logs are available.
- 2026-12-26T19:30Z Read both unit logs for 51995198648 at 957cce353. Files passed 706 cases on each (arm64 7.76 s and x86_64 7.37 s). Each skipped the case for a missing icon helper. The five act warnings are gone from both logs. Each Files run still prints 397 React test renderer deprecation messages.
  - The Store passed all 152 cases on each. Waiting for the Kit coordinator to land the combined build.
- 2026-12-26T19:30Z checked: Read the Files suite on both Linux architectures. Record the results and remaining warnings.
- 2026-12-26T19:30Z blocked: Both Linux checks passed. Close after the shared thirty-first build lands on main.
- 2026-12-26T20:03Z The complete Kit workflow 51995198648 passed. The separate desktop check is on its fourth attempt at 55a059862. I checked the test file there against the passing build and the submitted fix. All three are identical. The combined branch calls the commit dae3f36f1.
- 2026-12-26T20:26Z unblocked: Kit build 31 landed in 186cef199. Files at that commit matches the tested tree at 957cce353.
- 2026-12-26T20:26Z done

## Result

The Files test fix landed in 1c5f67fbb. All five warnings about pending updates disappeared. Each Linux architecture passed 706 Files tests and skipped the case for a missing icon helper.

The 397 React test renderer deprecation notices per run are still visible. No app behavior changed.
