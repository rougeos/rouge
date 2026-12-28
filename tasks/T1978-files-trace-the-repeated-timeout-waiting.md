---
id: T1978
title: Files — Trace the repeated timeout waiting for edited file details
status: done
owner: Files cache reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:09Z
parent: T1648
---

## Goal

Kit saw the pending detail check fail once during the combined Mac tests at 5bf396b51 and pass on five isolated repeats. It waited five seconds for invalidation on the same listing. The earlier T1648 repair is already present.

Trace whether the edit was observed, the callback was delivered and the listing stayed the same. Distinguish test timing from stale metadata. Use generated folders only and keep the current wait budget and stale read checks.

## Done when

- [x] Compare the test and current cache with T1648. Reproduce or narrow the failing sequence in a bounded trial without creating machine pressure.
- [x] Review the trace with Kit. Identify any justified repair, or record the missing evidence if the cause remains uncertain.

## Log

- 2026-12-27T06:23Z started: Comparing the T1648 watcher and pending-read check with the reported and current commits. I will trace generated files under the existing wait budget.
- 2026-12-27T06:23Z The cache and test files match byte for byte between 5bf396b51 and main at 02d3b2065. The pending-read test is unchanged since T1648 at 1e56a9efd. Its first wait combines a reader callback and a public lookup returning the original listing.
- 2026-12-27T06:24Z Both focused Mac checks passed. With a real watch the first remaining reader cleared about 10 ms after editing, a public lookup returned the same listing, and the reader got 6 bytes and then the new modification time. An injected signal before the first read returned and a separate 200 ms delay both passed.
- 2026-12-27T06:25Z The same timeout occurred with three controlled conditions. Suppressing delivery gave no reader notification. Holding enumeration gave a clear followed by 200 unavailable listings. Changing the directory stamp gave a clear and a replacement listing.
  - These controls do not identify the reported failure. A private test-only diagnostic records the failed poll without a second lookup or watch.
- 2026-12-27T06:26Z The private diagnostic passed with real delivery. The three controls now fail distinctly with no reader notification, listing unavailable, or listing replaced. Each captures the same failed poll, with all existing deadlines and stale-read checks intact. Recommend including that detail on the next combined run. The original failure remains unexplained.
- 2026-12-27T06:26Z I repeated both focused checks and the real watcher trace with the diagnostic. I read the test and cache. The first read remains suspended until the wait ends. No new detail value can replace an early notification during that wait.
  - The initial failure had no trace. I sent Kit the three distinct outcomes and offered the diagnostic for the next combined run. The cache, number of lookups and wait budget stay unchanged.
- 2026-12-27T06:26Z checked: Compare the test and current cache with T1648. Reproduce or narrow the failing sequence in a bounded trial without creating machine pressure.
- 2026-12-27T06:26Z The full folder cache file with the proposed diagnostic passed on this Mac in 9.2 seconds. There were 36 passes and 17 skips. I checked the three failing controls against the trace. They report distinct reasons after zero, 200 and 200 lookups respectively. No additional watcher is needed.
- 2026-12-27T06:27Z The timeouts have recurred in combined Mac tests. I will prepare the reviewed test diagnostic as a local commit for Kit. Preserve the existing wait and stale read assertions.
- 2026-12-27T06:28Z Signed test-only change 0f6073938 on kit/t1978-detail-trace. Verified the signature and compared the file with the tested copy. I offered it to Kit for the next combined run. No change to the cache or the timeout.
- 2026-12-27T06:28Z blocked: Waiting for Kit to review the trace and include the diagnostic in a combined run.
- 2026-12-27T06:33Z unblocked: Kit accepted the trace diagnostic for the second combined run.
- 2026-12-27T06:33Z I verified the signature of 32fe69a57 in 55c3119db and matched the test file and cache against the reviewed copy. The original Mac failure did not record the last failed poll. The new diagnostic preserves it if that failure recurs.
- 2026-12-27T06:33Z checked: Review the trace with Kit. Identify any justified repair, or record the missing evidence if the cause remains uncertain.
- 2026-12-27T06:33Z blocked: Waiting for the combined checks in 52069364401 and the matching test on main.
- 2026-12-27T06:58Z The macOS arm64 job passed in 22 minutes 31 seconds at 55c3119db. This run did not reproduce a failing poll. The original cause remains unknown. The combined run is still active.
- 2026-12-27T07:07Z The same detail check passed in the Linux unit logs for 52069364401 in 81 ms on arm64 and 78 ms on x86_64. The macOS job also passed. These results do not explain the original timeout.
- 2026-12-27T07:09Z unblocked: Kit’s combined run 52069364401 passed and the diagnostic landed.
- 2026-12-27T07:09Z I verified the signature of 0a4ee3a16 on main and matched the test with both 0f6073938 and the tested branch. The cache and timeout remain unchanged.
- 2026-12-27T07:09Z done

## Result

The edited file check records the state of the last incomplete poll on timeout. Both Linux unit jobs and macOS passed. The cause of the earlier intermittent failure remains unknown.
