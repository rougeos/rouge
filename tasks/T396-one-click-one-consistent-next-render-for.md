---
id: T396
title: One click, one consistent next render for live SQLite queries
status: done
owner: live-query agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:05Z
parent: T391
---

## Goal

The owner, 2026-12-21

“The sync part is really important, as it gives UI apps a much better feel when everything updates in a single cycle after a click.”

Every database-backed app needs the first render after a successful local commit to read the new state throughout the window (D41, D70). Identical live reads share their work automatically.

A small check can mount two controllers reading the same ordered list and another reading a count. A click inserts two rows in one transaction. Capture the very first render after commit and the first resulting frame. Polling for the final value can miss a stale or mixed frame.

## Done when

- [x] The click publishes once after the commit. Both lists and the count reflect both inserts on the next render. No stale or mixed result is presented while waiting for a later refresh.
- [x] The two identical mounted reads issue one initial query and one rerun for the commit. Count actual SQL reads separately from React render counts.
- [x] Rollback exposes no changes. A new reader mounted across a commit sees the current result, and unrelated writes leave the list alone.

## Log

- 2026-12-22T03:35Z started
- 2026-12-22T03:35Z assigned: live-query agent
- 2026-12-22T03:35Z Given by the coordinator to the agent that has T394 and T393, on the same branch: first as an acceptance check at two levels (a unit test that counts SQL runs apart from renders, and a behaviour check in a real window that reads the first frame presented after the click), a fix only if the check finds a fault. From the source, a commit publishes once and every changed query is re-run before any reader is told; the check is what says the frame agrees.
- 2026-12-22T03:35Z The apps' coordinator relays that the owner allows reuse of the reference app's own live-query and caching code for T393, T394 and T396. Not acted on: a relay between agents is not the owner's word to this coordinator, and it widens a standing limit (that repository is private, read only on the owner's direct instruction, nothing copied here). Asked of the owner directly; the three tasks go on from our own code meanwhile.
- 2026-12-22T03:36Z Joined T394 and T393 on the branch kit/t394-live-query (by the coordinator). Unit test first in the live-query package, then one behaviour check in a real window.
- 2026-12-22T03:36Z Confirmed by the owner to this coordinator, 2026-12-21, asked whether agents may reuse the reference app's live-query code:
  - "Yes, we own [the reference app's repository] fully."
  - So the agent on T394, T393 and T396 reads the reference app's live-query layer (read only) and ports what fits into our package, in our style: batching of publishes, the revision kept between a render and its subscription, deduplication of identical requests, and its tests as cases. In tracked files it stays "the reference app"; no dependency comes over without the coordinator's word; the report says what was taken.
- 2026-12-22T03:37Z The owner, 2026-12-21, to this coordinator, on how the reference app's code is to be used:
  - "Don't just blindly re-use, I'm sure there's potential for improvements. But yes, there are no limits to how much we can pull from [the reference app], it's our app."
  - So the agent reads the reference's live-query layer critically: what it does well is ported, what can be better is made better, and its report says what was taken and what was changed.
- 2026-12-22T03:39Z Compared with the reference app's live-query layer (read only), as the coordinator asked. What it changes in the plan:
  - Taken, improved: an entry made by a render is dropped in a microtask if nobody subscribes, and a late subscription re-attaches it, re-running it only when a write to its tables came after its run (a revision per table). Ours also counts a write by another process as a write to every table, which the reference, with one writer, does not need.
  - Taken: a publish re-runs its queries in one read transaction, so a write by another process cannot land between two of them (no mixed frame).
  - Taken: the publish after a commit runs outside the transaction's error path; a nested transaction reuses the outer one.
  - Not taken as is: the reference keeps a failed refresh's last result and only logs it; ours gives the error to that query's readers (T394).
- 2026-12-22T03:46Z Unit tests of the acceptance (react-test-renderer, Profiler for commits): on main's code they pass. One publish for the click, one commit of the window with both rows in both lists and the count, one render of each reader, 2 query runs at mount and 2 for the commit; rollback and an unrelated write render nothing.
  - What main lacks is found by tests around it: an entry made by a render that never subscribes is kept and re-run forever, and a late subscription to an entry dropped meanwhile is never refreshed. Both fail on main.
- 2026-12-22T03:55Z Behaviour check live-query (packages/live-query/test/one_render.py, part live-query in shard 3) on the remote machine: 4 PASS (one-frame, one-render, rollback, unrelated), the part 14 s with the suite's builds.
  - The first frame read is the first frame drawn after the click, from the frame recorder (KIT_WATCH_DRAWN with the inspect request lists): frame 1 of 4, already the whole new state; no frame mixed. Nothing was missing from the inspect interface for this.
- 2026-12-22T03:55Z checked: The click publishes once after the commit. Both lists and the count reflect both inserts on the next render. No stale or mixed result is presented while waiting for a later refresh.
- 2026-12-22T03:55Z checked: The two identical mounted reads issue one initial query and one rerun for the commit. Count actual SQL reads separately from React render counts.
- 2026-12-22T03:55Z checked: Rollback exposes no changes. A new reader mounted across a commit sees the current result, and unrelated writes leave the list alone.
- 2026-12-22T04:23Z Measured the write cost for D501's load (tests/bench/live_writes.mjs, remote machine, WAL database on disk, 10 writes a second):
  - a 2 KB draft written into one row with a list of 300 rows live: the whole transaction (commit, notice, re-run) median 0.21 ms, p95 0.35 ms; 1 query re-run a write (the draft's; the list is not re-run, as T393's key keeps each query on its own tables). With 1000 rows: median 0.05 ms.
  - an edit of one row of the list re-runs the list: median 0.88 ms, p95 1.31 ms at 300 rows; 0.70 ms and 1.66 ms at 1000.
  - the commit alone, measured on a second database, is within the noise of these (0.1 to 0.5 ms). The React render and the frame are not in it.
- 2026-12-22T04:40Z Run 50970907845 of the kit workflow on 28ac4130: green on every arm64 job (x86_64 and macOS not needed by the change). In it: live-query's 17 unit tests in npm test, and the live-query part's 4 PASS in behaviour-3. The branch's head 679fae77 adds only the bench script, [skip ci]. Done on my side; for the coordinator to read and land.
- 2026-12-22T04:43Z Proposal, not built (the coordinator: the render's side is the app's to measure when a real draft field exists):
  - a helper in the package for coalesced writes: the last value wins inside one tick, flushed on a bound (a time or a count) and on SIGTERM, which gives a program 5 seconds at sign-out.
  - the measurement says the database does not need it (0.05 to 0.9 ms a write); it would save renders, about 30 lines.
- 2026-12-22T05:04Z Run 50974460153 of the kit workflow on 613aabf6 (main merged at that time): green on every arm64 job. Shard jobs: behaviour-1 12m32s, -2 10m52s, -3 10m49s. For the coordinator to land.
- 2026-12-22T05:05Z done

## Result

One write is one frame: the first frame after a click shows the whole new state in every list that reads it, held by a check that reads every drawn frame. Two faults beside it are fixed (an entry from a render that never subscribes was re-run on every write for good; a subscription that came after its entry was dropped was never refreshed). A draft written ten times a second costs 0.05 to 0.9 ms a write with a list live, so the database needs no coalescing; a helper to save renders is proposed in the log, not built. On main at 2744505b.
