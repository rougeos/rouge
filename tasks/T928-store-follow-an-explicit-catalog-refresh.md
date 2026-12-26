---
id: T928
title: Store — Follow an explicit catalog refresh through completion
status: done
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:50Z
parent: T508
---

## Goal

T913 lets the Store reread its local inventory. Fetching new information from one catalog is a separate, explicit action. With the OS service in T807 this can take about 20 seconds on the first request.

Follow a single Refresh request with the typed Kit reader. The service can continue after the Store disconnects. Show only progress associated with the correct source, and keep access information tied to the selected build.

Build the nonvisual operation with generated sources. Do not contact a real catalog, change applications or modify the registered design.

## Done when

- [x] Use the public Kit client with generated service answers. Verify waiting, asking, progress, repeated notices, changed and unchanged catalogs, errors and disconnection. A dropped reply must never imply that a server operation stopped.
- [x] Keep the last inventory available while stale. After completion or an uncertain result, reread the local inventory without repeating Refresh. Check duplicate presses, a source switch and stale progress. Preserve the selected app and its source.
- [ ] Review against T807 and verify both Linux targets before landing. Keep the design and live image checks separate.

## Log

- 2026-12-23T17:06Z started
- 2026-12-23T17:06Z Read T807, T817, T913 and the earlier service trial. Refresh can continue after disconnect and even an error can leave a replacement catalog. The automatic reread must use List and local Access without repeating Refresh or initiating a network Look.
- 2026-12-23T17:07Z All 15 Store tests passed in the first draft, including switched watches, repeated notices, changed and unchanged catalogs, rejected or interrupted requests, a failed reread and grant matching after an installation changed. Checking actual Kit socket delivery next.
- 2026-12-23T17:08Z The default Kit client followed the saved T516 image replies over a private socket. Completed, disconnected and Offline trials each sent Refresh, List and Access once. The attachment uses no live service. Only explicit reload asked for the same page’s network Look again.
  - The controller distinguishes an enabled page awaiting an explicit lookup, a pending lookup and an unavailable source. Changing the selected commit on the same page did not cause a network request.
- 2026-12-23T17:08Z checked: Use the public Kit client with generated service answers. Verify waiting, asking, progress, repeated notices, changed and unchanged catalogs, errors and disconnection. A dropped reply must never imply that a server operation stopped.
- 2026-12-23T17:08Z checked: Keep the last inventory available while stale. After completion or an uncertain result, reread the local inventory without repeating Refresh. Check duplicate presses, a source switch and stale progress. Preserve the selected app and its source.
- 2026-12-23T17:08Z Sent the two-file draft for coordinator review before signing. All 16 Store tests, strict Store type checking and the diff check passed. A List after disconnect is a snapshot. The unknown outcome stays visible because the server can finish later. Linux checks and live integration remain separate.
- 2026-12-23T17:08Z blocked: Awaiting the apps coordinator’s review before signing. Both Linux checks are pending.
- 2026-12-23T17:09Z unblocked
- 2026-12-23T17:09Z Reproduced both stale actions before the guard. A saved callback from a previous List aborted a valid watch and requested a now-disabled source. A callback invoked after unmount sent a second call.
- 2026-12-23T17:09Z Refresh now checks the committed List identity before touching a watcher. Reload invalidates saved actions immediately, including in the same event, and unmount clears them. Switching between two current enabled sources still works.
  - All 18 tests, strict Store type checking, diff check and socket replay passed. Sent the revised two-file patch for review.
- 2026-12-23T17:09Z blocked: Awaiting review of the stale action guard before signing. Both Linux checks remain pending.
- 2026-12-23T17:10Z unblocked
- 2026-12-23T17:10Z Signed local 38b947b40 on kit/t928-store-refresh above 666197e05. Committed diff exactly matched the approved two-file patch. Clean worktree, no push.
- 2026-12-23T17:10Z blocked: Waiting for both Linux checks through Kit before landing.
- 2026-12-23T17:10Z I verified the two-file patch against the signed commit 38b947b40 and read the callback failure cases and socket replay. The saved image replies from T807 covered actual service data. The live service is separate in T931.
- 2026-12-23T17:10Z blocked: Asked Kit to include 38b947b40 after T913 in the next shared check. Waiting for both Linux results.
- 2026-12-23T17:16Z Kit accepted 38b947b40 for the second shared build, after the Store inventory change in the first.
- 2026-12-23T17:47Z blocked: Verified the reviewed patch in Kit run 51398035679 at d6579deaa. Waiting for arm64 and x86_64 results by 18:52 UTC.
- 2026-12-23T18:14Z Read arm64 job 158816070024 in run 51398035679 on d6579deaa. Only an explicit refresh started a request. Late replies could not end a newer refresh.
  - Store passed 18 tests and Files passed 327. The check for a missing image helper skipped because the helper was present. The x86_64 result is outstanding.
- 2026-12-23T18:32Z Kit landed 1f959d884. Compared every file in apps/ at ccb7327f2 on main against d6579deaa from run 51398035679. The trees match. Still checking x86_64.
- 2026-12-23T18:50Z Read x86_64 job 158838993452 and arm64 job 158816070024 from 51398035679. Each passed 386 Apps checks with two missing-helper cases skipped. Five separate Kit system checks failed on x86_64 and are tracked in T937.
  - The entire apps tree matches main. Kit landed the changes before we received both results. Asked Kit to preserve the order in future joint runs.
- 2026-12-23T18:50Z done

## Result

Store follows an explicit refresh and ignores late replies from an older request. Landed at 1f959d884. Live service checks remain in T931.

Both Linux app suites passed. The timing item remains unchecked because verification finished after landing.
