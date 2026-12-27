---
id: T1891
title: Files — Stop retaining thumbnail retries for rows that left the screen
status: in-progress
owner: Files pictures agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:26Z
blocked: Waiting for Kit’s combined run 36 on x86_64 and arm64, then a comparison with the landed Files changes.
parent: T1884
---

## Goal

T1884 showed one stalled refresh retaining a closed listing through every old scroll request. Limit pending callbacks to the refresh and current readers. Keep two shared decoder slots and a single retry for each surviving row. Preserve changes to listing identity and Quick Look’s ownership of published images.

Make a small correction in the existing Files cache and queue. No design change.

## Done when

- [x] Supply a focused code change against main. Show the growing waits on the parent, their removal when rows leave or the queue closes, and success for another reader. Check replacement, abort, cache shutdown and type safety.
- [ ] Review the regression tests and the signed change, check the integrated Files suites on both Linux targets and match the landed files.

## Log

- 2026-12-27T01:21Z started
- 2026-12-27T01:23Z The pending refresh owns a promise callback for every earlier scroll request. A new listing can also schedule a retry before that callback runs, replacing the controller that would have canceled it. I am checking both paths against the original queue.
- 2026-12-27T01:24Z For 96 visible row changes, the parent retained 97 refresh callbacks and 97 retry replies after closing the scrolling reader. The candidate kept one of each for the remaining reader. That reader decoded once when the refresh finished. Focused Files types passed.
- 2026-12-27T01:25Z Retiring the old controller when a retry becomes ready also fixed the earlier signal left live after Close. In both orders of listing and stale reply, the old answer became false during the hold and the current row retried once.
  - Same-name replacement and cache shutdown rejected old rows. The closed queue was collectible before the refresh returned, with and without counters. Two decoder slots and the image held by Quick Look survived as expected.
  - Strict Files types passed. Of 54 focused local checks, 52 passed and the two Linux byte-name checks were skipped. The two-file patch is ready for independent regression review.
- 2026-12-27T01:25Z checked: Supply a focused code change against main. Show the growing waits on the parent, their removal when rows leave or the queue closes, and success for another reader. Check replacement, abort, cache shutdown and type safety.
- 2026-12-27T01:25Z I reviewed and signed 8c9a5d3af on the current main revision. The two-browser replay went from 97 retries after Close to one. The closed queue was collectible during the held scan and the remaining reader decoded once. No outstanding file handles, decoder work or late notifications remained at the end.
  - Strict Files types passed. Across six focused Mac suites, 112 passed and 28 were skipped. The change and T1892 went to Kit for joint run 36.
- 2026-12-27T01:25Z blocked: Waiting for Kit’s combined run 36 on x86_64 and arm64, then a comparison with the landed Files changes.
- 2026-12-27T01:26Z Kit reviewed the shared wait and accepted the signed change for the next combined run. No Kit filesystem changes are needed.
