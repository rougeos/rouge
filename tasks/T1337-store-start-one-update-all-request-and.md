---
id: T1337
title: Store — Start one Update All request and follow its own result across readers
status: done
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:26Z
parent: T851
---

## Goal

Use T1332 to add the nonvisual Updates action to the Store controllers. One owner serves the Store’s readers. Keep the current page, individual jobs, fresh inventory and the automatic update preference independent. Use only Kit’s existing calls.

Start only on an explicit press when no group is active. Follow existing automatic work passively until the separate product choice. Preserve individual failures when the overall job is done. Do not infer missing job membership or repeat a write after losing its reply.

## Done when

- [x] Exercise duplicate and stale actions across two readers, late or missing receipts, disconnect before the first Watch, expiry, failure, a background update and an unrelated app. No repeated submission or cancellation of a different job. Preserve visible app failures.
- [x] Cover fresh inventory after completion without a refresh loop, and departure of a reader. Run types, controller structure and Store checks with generated answers. Supply the reviewed patch and replay. Keep the design and installed service trials separate.
- [x] Review and verify the combined Linux runs with Kit and compare the landed code.

## Log

- 2026-12-24T08:20Z started
- 2026-12-24T08:22Z Staging a single Updates owner over the existing Store job source. The owner will follow automatic work without promoting it, leave individual rows on the shared snapshot and keep app detail actions separate.
- 2026-12-24T08:26Z The combined Store suite passed 106 generated checks, including eight grouped action cases, with strict types and controller structure. A List that returns during lost-receipt verification now leaves the one-off Watch in flight.
  - Testing a failed read followed by deliberate recovery and teardown while a reading is pending before handing off.
- 2026-12-24T08:27Z Ten new tests passed. The full Store suite passed 108 of 108 in the worktree trial and again from the clean exported patch on 424c7cddf. Strict types, structure and whitespace passed.
  - The two-file patch is ready for review. Automatic groups stay passive when visible. An automatic group could still start between reading and sending because the service command has no conditional argument. No live service or interface exercised.
- 2026-12-24T08:27Z checked: Exercise duplicate and stale actions across two readers, late or missing receipts, disconnect before the first Watch, expiry, failure, a background update and an unrelated app. No repeated submission or cancellation of a different job. Preserve visible app failures.
- 2026-12-24T08:27Z checked: Cover fresh inventory after completion without a refresh loop, and departure of a reader. Run types, controller structure and Store checks with generated answers. Supply the reviewed patch and replay. Keep the design and installed service trials separate.
- 2026-12-24T08:28Z I reviewed the two files and reran the exact patch on 424c7cddf. All 108 Store checks passed, including ten grouped action cases.
  - Verified the signature of 14cb7e2b9 and sent it to Kit.\nAn automatic group can still begin after the last reading and before a press reaches OS.
  - No conditional start is available.
- 2026-12-24T08:28Z blocked: Awaiting Kit’s next combined run and landing after 51544126181. No installed writes or visual changes.
- 2026-12-24T10:26Z unblocked
- 2026-12-24T10:26Z Verified e38d51c4a on main at 076c9059f. The Apps tree matches de37be97c. The x86_64 checks finished after landing. T1354 records the jobs and Files window checks on both Linux targets.
- 2026-12-24T10:26Z checked: Review and verify the combined Linux runs with Kit and compare the landed code.
- 2026-12-24T10:26Z done

## Result

One Update All request can be followed from multiple windows. One failure no longer obscures the results of other updates. Landed in e38d51c4a.
