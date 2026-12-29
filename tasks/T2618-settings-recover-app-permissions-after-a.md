---
id: T2618
title: Settings — Recover App Permissions after a service restart
status: done
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T15:06Z
parent: T498
---

## Goal

A person who leaves App Permissions open should see verified choices again when the service returns. In T2608, Kit restores the shared list of answers. Settings also reads each app’s installation and permissions directly.

Resume closed reads after a pause and listen for fresh answers. Keep the saved microphone and identity choices tied to the current installation and answer revision. If a check before saving is interrupted, only a new press can request a write.

## Done when

- [x] Verify an interrupted Watch, List, Access and per-app answer read. After a five-second outage the page recovers without reopening, including when the shared answers list comes back.
- [x] A replaced installation, a retired page and an uncertain write cannot replay a save. Keep verified unrelated rows usable and explicit refusals visible.
- [x] Check both architectures with the T2608 public interface. Record the first installed Settings check separately on T498.

## Log

- 2026-12-29T13:04Z T2608 restores the shared source in desktop 72. The current Settings controller drops its separate Watch when the answers are unavailable, so later changes are ignored. Its List and Access also need to recover. Asked Kit which public exports will be available. The desktop 72 window is closed for new Apps pieces.
- 2026-12-29T13:04Z blocked: Waiting for Kit T2608 in desktop 72 and confirmation of the public interface. Check the shared source and the page together in the next Apps cycle.
- 2026-12-29T13:05Z Verified the isClosed export and updated guidance on the candidate desktop 72 at 98b52d0e38. It covers unknown/closed and notSent/noConnection. followAlways stays inside Kit. The page should follow the returning answers source and own only its additional reads.
- 2026-12-29T13:05Z blocked: The Kit export and the recovering answers source are on the desktop 72 candidate at 98b52d0e38. Take the landed revision for the next Apps cycle.
- 2026-12-29T14:08Z unblocked: Desktop 72 landed on main at 5d1470103d. Verified the public isClosed export and the shared answers recovery.
- 2026-12-29T14:08Z started: Check the App Permissions controller with interrupted reads and a fresh mounted source. Save actions require a new press.
- 2026-12-29T14:09Z Traced the two read paths. Kit retries a closed shared Read and publishes its return after unknown. Settings must keep listening then and handle only its own Watch, List, Access and single-app Read.
- 2026-12-29T14:10Z All 16 existing App Permissions tests passed on untouched desktop 72. The public isClosed is available. Kit owns the answers list and its retry. Keep watching that list while Settings recovers the additional installation and access reads.
- 2026-12-29T14:11Z Prepared eight controller tests with a controlled clock for the coordinator to run on the original page and the repair. The cases cover partial rows, a five-second outage, stale callbacks, refusals and interrupted saves.
- 2026-12-29T14:13Z Added paused reads that double their delay up to thirty seconds. A closed single-app read leaves the other rows usable. Starting a save cancels that scan, and a failed installation check can schedule only a new page read.
- 2026-12-29T14:15Z Added two more tests for a late Access reply after a reinstall and an uncertain save while the shared answers are unknown. The coordinator has the ten new checks and the controller changes for verification.
- 2026-12-29T14:15Z On the unchanged desktop 72 controller, seven of the first eight new cases failed. All 16 previous cases still passed. Rechecking with two more cases for an uncertain write and reinstall.
- 2026-12-29T14:16Z Nine of ten new cases failed before the change. All 26 App Permissions cases passed on the repair, including the new uncertain-write and reinstall cases. Settings type checking passed.
- 2026-12-29T14:17Z checked: Verify an interrupted Watch, List, Access and per-app answer read. After a five-second outage the page recovers without reopening, including when the shared answers list comes back.
- 2026-12-29T14:17Z checked: A replaced installation, a retired page and an uncertain write cannot replay a save. Keep verified unrelated rows usable and explicit refusals visible.
- 2026-12-29T14:17Z Reviewed the read and save paths on desktop 72. The page leaves Kit in charge of the shared answers. It retires an old read before changing a choice and checks the installation again. Only the initial press can ask for a write.
  - All 123 Settings cases and six component structure checks passed. The bundle built without warnings. The controlled clock covers the interrupted reads and a five-second outage.
- 2026-12-29T14:17Z blocked: Checking a5b251886a on both architectures in run 52539399468. The first installed Settings check will follow on T498.
- 2026-12-29T14:21Z Run 52539399468 selected the Apps checks with the existing desktop build. All four unit and screen jobs were running at the first check after the plan. The plan took 12 seconds and the previous pair of unit jobs took just under eight minutes.
- 2026-12-29T14:26Z Both screen jobs passed, in 4m49s on arm64 and 5m03s on x86_64. The arm64 unit job passed in 7m48s. Waiting on the x86_64 unit job.
- 2026-12-29T14:30Z The x86_64 unit job took 5m58s just to check out the repository. Downloading the existing build took two seconds. The tests began 6m25s after the job started and were still running at 14:30 UTC.
- 2026-12-29T14:32Z unblocked: Read all four job logs from 52539399468. Both unit suites passed, including all new interruption cases. Each screen job passed 332 component checks and two conformance checks. Both fresh installs drew 100 entries without failure. No unjudged results.
- 2026-12-29T14:32Z Landed in signed merge d66c3e8726 on main. Confirmed that the controller and its tests match the branch, with no other product change. The x86_64 unit job passed in 13m42s. The npm tests took 6m28s on each architecture.
- 2026-12-29T14:32Z checked: Check both architectures with the T2608 public interface. Record the first installed Settings check separately on T498.
- 2026-12-29T14:33Z blocked: The branch passed and the Settings change is on main. Waiting for the full result of main run 52542182632 on d66c3e8726. The installed check stays on T498.
- 2026-12-29T15:03Z Main run 52542182632 had 37 successful jobs at 15:02 UTC. Only the second x86_64 behavior job was still running. No checkout took more than eight seconds.
- 2026-12-29T15:06Z unblocked: Main run 52542182632 on d66c3e8726 finished with 38 successful jobs and 11 skipped. Checked the two unit logs for the new cases. Both Settings screen groups passed in a shard with 834 checks per architecture. The separate canvas switching times were unjudged on both machines. On arm64 no switch was late. On x86_64 eleven were late across seven framework examples. Sent the measurements to Kit for T2600.
- 2026-12-29T15:06Z done

## Result

Settings now resumes interrupted App Permissions reads without reopening the page. A fresh press is needed after an interrupted save. Verified rows stay usable while another app recovers.

Landed in d66c3e8726. All 123 local Settings cases passed. The unit and screen checks passed on both architectures in 52539399468 and on main in 52542182632. The separate canvas timing check remains with Kit in T2600.

T498 covers the first installed trial on an image that includes this change.
