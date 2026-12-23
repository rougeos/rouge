---
id: T955
title: Files — Share unchanged transfer rows across views
status: done
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:35Z
parent: T797
---

## Goal

With 1,000 short operations and four views, rebuilding every row on each change took 506 ms over the batch in T953. An active copy should not force Files to rebuild hundreds of unchanged results.

Compare reusing stable rows with sharing a single read for one update. Keep the simplest measured improvement. Preserve synchronous notifications, the current time for speed readings and the exact outcome used by each action.

## Done when

- [x] Replay T953 with the same counts, progress and readers. Separate the gain over one reader from that over four. A read when the clock advances must still show a stalled writer.
- [x] Test an action taken inside a notification, including cancellation, conflict, stale actions, Quit and a result removed while other views remain open. Previous rows stay unchanged. Keep public results separate from private file identities.
- [x] Review the change, recheck the queue, speeds and producers, and wait for both Linux targets before landing.

## Log

- 2026-12-23T18:08Z started
- 2026-12-23T18:09Z Started from d6579deaa with the T953 replay. A single shared read per notification still rebuilds every row for one reader. Trying lazy reuse for queued and finished rows while active operations remain fresh on each read. Conflicts remain separate because the current tests deliberately mutate a shown conflict before Keep Both.
- 2026-12-23T18:11Z First comparison with 1000 yielded short jobs and a host. One and four readers took 157 and 582 ms before, 168 and 170 ms sharing one read per notification in scratch, and 21 and 52 ms with stable rows. Four progress readers took 315, 79 and 20 ms respectively.
  - Keeping stable rows. The queue still computes rates for active copies at each read, including a later subscriber within the same notification. Nested notification tests cover conflict, cancellation, Quit and dismissal. Frozen result copies protect stale actions and nested sizes.
- 2026-12-23T18:12Z Final replay with 1000 yielded completions and host. One reader took 20.34 ms and four took 49.93 ms. The median largest event-loop gap with four readers fell from 2.20 ms to 0.83 ms. A worst-case microtask burst still held the event loop for 48.65 ms. Two high-frequency progress streams plus 998 retained results took 5.34 ms and 20.15 ms with one and four readers.
  - Type checking passed. Queue, speed, producer and folder-cache suites passed 81 tests on macOS with 48 skips and 120 on Linux arm64 with nine native addon skips. The regression tests exercise nested updates, time advancing between readers, old actions, nested sizes, cancellation, Quit and dismissal.
- 2026-12-23T18:12Z checked: Replay T953 with the same counts, progress and readers. Separate the gain over one reader from that over four. A read when the clock advances must still show a stalled writer.
- 2026-12-23T18:12Z checked: Test an action taken inside a notification, including cancellation, conflict, stale actions, Quit and a result removed while other views remain open. Previous rows stay unchanged. Keep public results separate from private file identities.
- 2026-12-23T18:12Z blocked: Unsigned change ready for Apps review. Both Linux targets and the native addon remain for the combined checks.
- 2026-12-23T18:12Z Signed bec22272c6496046f8767abf3d3350f225e0b70a on kit/t955-files-transfer-rows. Compared the three-file diff with the approved patch before and after the commit. No push or workflow. Joint Linux checks still required.
- 2026-12-23T18:13Z Reviewed the queue, result identity and rate calculations. Checked the replay and focused logs, verified the signature and compared bec22272c to the approved change. Sent it to Kit for joint checks. The 49 ms worst case was a simulated burst of immediately resolved promises.
- 2026-12-23T18:13Z blocked: Waiting for Kit to confirm the shared run and for native checks on both Linux targets.
- 2026-12-23T18:21Z Compared bec22272c with d2f1246fc on kit/joint-c1. The patch matches. Waiting for the combined run.
- 2026-12-23T18:21Z blocked: The change is on kit/joint-c1. Waiting for native checks on both Linux targets.
- 2026-12-23T18:40Z Confirmed the reviewed change in Kit run 51407557066 on kit/joint-c2 at 3703f545c. The run began at 18:31 UTC. Check both Linux targets before closing.
- 2026-12-23T18:40Z blocked: Waiting for the results of Kit run 51407557066 and the landing. Check by 19:31 UTC.
- 2026-12-23T19:02Z Read the arm64 unit log of 51407557066 on 3703f545c. Files passed 368 checks. The missing-helper case skipped because the helper was available. The x86_64 build has started.
- 2026-12-23T19:33Z unblocked
- 2026-12-23T19:33Z Read both unit logs from 51407557066 at 3703f545c. On each Linux target Files passed 368 checks and skipped the one for a missing picture helper. All five app suites passed 427 checks per target. Sent Kit the approval to land. Compare the Files tree on main before closing.
- 2026-12-23T19:33Z checked: Review the change, recheck the queue, speeds and producers, and wait for both Linux targets before landing.
- 2026-12-23T19:33Z blocked: Waiting for Kit to land the approved joint tree on main.
- 2026-12-23T19:35Z unblocked
- 2026-12-23T19:35Z done

## Result

Transfer views reuse unchanged rows while the underlying queue continues to update actions and speeds. T797 covers presentation.

Landed in f079f19aa. The Files tree at 4412a5210 matches run 51407557066 on both Linux targets.
