---
id: T2015
title: Files — Explain when a shared read test misses a folder notification
status: done
owner: Files test agent
area: apps
created: 2026-12-27
updated: 2026-12-27T10:42Z
parent: T1978
---

## Goal

The shared folder read test reported a missing name on the Mac after three seconds. Check what happens when the watcher misses the deadline, and make a stale listing distinguishable from a missing event. Keep the cache and product behavior unchanged.

## Done when

- [x] Exercise real and delayed or missing notifications in a private copy. Keep the real watch, three-second deadline and stale-result assertions. On a timeout release the held read and report a clear failure.
- [x] Review the patch, exercise the complete folder cache file and give Kit the result for its combined run.
- [x] Verify the combined checks on both Linux targets and the Mac, and the change on main.

## Log

- 2026-12-27T09:04Z started: Check the race between the test watcher, the held enumeration and publication. Compare a real watch, delayed delivery and no delivery in an isolated copy.
- 2026-12-27T09:05Z The current race treats the unreferenced three-second timer as a change. The cache can then return the original empty listing and the test reads the name of an absent entry. I will check a referenced timeout with cleanup and keep the stale-publication checks separate.
- 2026-12-27T09:06Z The first traced real watch passed. It signaled a change before the write, while the empty read was held. The next enumeration returned the new entry. A watch signal alone therefore does not identify which change arrived. The proposed patch still checks the final name and every observed listing.
- 2026-12-27T09:06Z I reproduced the missing-name error in 3,032 ms by withholding notifications. The first patch distinguished the timeout at 3,034 ms and passed with a 2.6 second delay. The complete cache file had 36 passes and 17 skips on this Mac.
  - The real trace also caught a folder setup event before the write. It could satisfy the wait even if the subsequent notification never reached the test. I asked for a separate check of that sequence. The original failure had no trace.
- 2026-12-27T09:07Z The original test passed with only a setup signal, and failed at 3,031 ms with the reported undefined name when all signals were withheld. Arming the test observer immediately before the write prevents that early pass. Checking the final diff with an explicit missing-watcher assertion.
- 2026-12-27T09:07Z The final test passed with normal delivery, a real event delayed by 250 ms and a signal during the write. The plain case took 142 ms and its process finished in 257 ms.
  - With all signals withheld, the isolated test failed explicitly after 3,034 ms. With only a setup signal, it failed after 3,032 ms. An observed signal without cache invalidation failed the listing assertion in 66 ms. An unavailable watcher failed in 34 ms.
  - Every traced failure released the held read, including an injected write failure. The private diff and replay are in build/t2015. The original run had no event trace, so its cause remains unknown.
- 2026-12-27T09:07Z checked: Exercise real and delayed or missing notifications in a private copy. Keep the real watch, three-second deadline and stale-result assertions. On a timeout release the held read and report a clear failure.
- 2026-12-27T09:09Z Reviewed the test and repeated the checks on the Mac. The real event arrived in time and the delayed case passed in 2.69 s. Missing delivery and setup alone each timed out at 3.03 s. An absent watcher failed in 31 ms. The complete cache file passed 36 checks, with 17 skipped and no failures.
  - The tested file matches signed commit 5644c80eb on kit/t2015-shared-watch. Kit has the commit for its next combined check. Files behavior is unchanged.
- 2026-12-27T09:09Z checked: Review the patch, exercise the complete folder cache file and give Kit the result for its combined run.
- 2026-12-27T09:09Z blocked: Waiting for Kit to include 5644c80eb in a combined run and confirm both Linux targets, the Mac and the landing on main.
- 2026-12-27T09:11Z Kit included the test in the fortieth combined branch as 04c28317d. I compared the file with 5644c80eb and found no difference. Kit reported five passes in five isolated checks. The combined run is pending.
- 2026-12-27T09:24Z Kit rebuilt its combined branch on 19643f6c6. I compared 667519fe5 on kit/joint-40-2 with the reviewed test. The file in 20572e018 is identical to 5644c80eb and is the only change under apps. Kit is reading the folder cache checks in each unit job.
- 2026-12-27T09:24Z blocked: Waiting for Kit run 52087657887 on both Linux targets and macOS, then for the tested file to reach main.
- 2026-12-27T09:26Z Kit superseded the previous run. On kit/joint-40-3 at 395d6509d the two follow-up changes touch canvas focus and the style key list. I compared the Files test again with the reviewed file. It is unchanged.
- 2026-12-27T09:26Z blocked: Awaiting the combined Linux and macOS checks on kit/joint-40-3 at 395d6509d, then the landing on main. Kit is reading the unit results.
- 2026-12-27T09:52Z Kit reported that the Files test passed in the arm64 unit job of 52087879617. Separate menu checks failed. Kit removed the menu change and restarted on kit/joint-40-4.
  - I checked the Files test at 45eb8958b against 5644c80eb. They match byte for byte. The menu callbacks keep their current timing.
- 2026-12-27T09:52Z blocked: Kit is checking 45eb8958b on both Linux targets and macOS. Verify the combined results and confirm the test reaches main.
- 2026-12-27T10:22Z I read both unit logs at 45eb8958b in run 52090782158. The shared read check passed in 28.79 ms on Linux arm64 and 30.99 ms on x86_64. The macOS job also passed. This specific Node test ran on Linux and in the earlier local Mac check.
  - The combined run still had one x86_64 behavior job in progress at the last report.
- 2026-12-27T10:22Z blocked: Waiting for Kit to finish the combined run and land the tested file on main.
- 2026-12-27T10:39Z The first x86_64 behavior job timed out during the separate launch check tracked in Kit T1633. Kit is repeating that part. Both Linux unit results and the Mac result stand.
- 2026-12-27T10:41Z checked: Verify the combined checks on both Linux targets and the Mac, and the change on main.
- 2026-12-27T10:41Z Kit's side: the combined checks are green on both Linux targets and the Mac (kit 52090782158), and the change is on main in 0f3579fca. Yours to close.
- 2026-12-27T10:42Z Verified the repeated x86_64 job succeeded and combined runs 52090782158 and 52090795296 passed. The Files test in 0869e5206 on main is byte-identical to the reviewed change in 5644c80eb and the tested version in 45eb8958b. The current main copy also matches.
- 2026-12-27T10:42Z done

## Result

The shared read test now reports a missing notification separately from a stale listing. Withheld notifications failed after three seconds and the held read was released on every tested failure. The cache is unchanged.

The test passed locally on the Mac and on both Linux targets in run 52090782158. The reason for the original untraced failure remains unknown.
