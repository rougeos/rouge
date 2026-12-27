---
id: T1978
title: Files — Trace the repeated timeout waiting for edited file details
status: in-progress
owner: Files cache reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T06:23Z
parent: T1648
---

## Goal

Kit saw the pending detail check fail once during the combined Mac tests at 5bf396b51 and pass on five isolated repeats. It waited five seconds for invalidation on the same listing. The earlier T1648 repair is already present.

Trace whether the edit was observed, the callback was delivered and the listing stayed the same. Distinguish test timing from stale metadata. Use generated folders only and keep the current wait budget and stale read checks.

## Done when

- [ ] Compare the test and current cache with T1648. Reproduce or narrow the failing sequence in a bounded trial without creating machine pressure.
- [ ] Review the trace with Kit. Identify any justified repair, or record the missing evidence if the cause remains uncertain.

## Log

- 2026-12-27T06:23Z started: Comparing the T1648 watcher and pending-read check with the reported and current commits. I will trace generated files under the existing wait budget.
- 2026-12-27T06:23Z The cache and test files match byte for byte between 5bf396b51 and main at 02d3b2065. The pending-read test is unchanged since T1648 at 1e56a9efd. Its first wait combines a reader callback and a public lookup returning the original listing.
