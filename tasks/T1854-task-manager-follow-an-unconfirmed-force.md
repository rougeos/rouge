---
id: T1854
title: Task Manager — Follow an unconfirmed Force Quit through a new reading
status: done
owner: Activity reader agent
area: apps
created: 2026-12-26
updated: 2026-12-27T00:03Z
parent: T506
---

## Goal

T1812 supplied its own outcomes. Kit T1809 now distinguishes a request never sent from one whose reply was lost. Check what a caller learns through the public one-start function. Use a recording test double and generated launch readings only.

Do not use a running app, a desktop service or a real system helper. Keep the trial private. The group action and its launch identities still belong to Kit T1151.

## Done when

- [x] Compare an unsent request, a known refusal, a lost answer and completion through the Kit caller. Check delivery counts with a control on the earlier revision and record where the public result changes.
- [x] Follow the next reading with the original copy present, absent or replaced. Check for automatic retries and stale actions, including a late response after a different selection. Provide a bounded replay and state the remaining limits.

## Log

- 2026-12-26T23:58Z started
- 2026-12-26T23:59Z Found the comparison point. 3b47780c0 is a merge, with ddfccb4db the main parent. forceQuit and apps.runs use the same call shape. Family teardown now considers whether the helper started.
  - Before running a case I will require a private inert marker as the only helper candidate, replace spawn with an in-memory recorder and deny subprocesses in the test process.
- 2026-12-26T23:59Z Both archived revisions passed the preflight with zero calls. Node denied children, workers, native add-ons, network and file writes. The only matching helper candidate was a private empty 0400 file. The process boundary is locked to an in-memory units recorder before importing Kit.
- 2026-12-27T00:00Z Prepared the public-call and follow-up reading cases. The Mac pressure guard deferred the first trial before the comparison started. No request was issued.
- 2026-12-27T00:01Z Main ddfccb4db called a lost reply unavailable after one recorded delivery. Kit 3b47780c0 called the same case unknown. Both gave unavailable for zero deliveries during restart, and preserved a known refusal and completion after one delivery each.
  - A new launch reading said original present, absent or replaced. No case retried itself. A late reply for A left B waiting or refused. An invalid new selection also resets the private T1812 status to idle before it rejects the choice.
- 2026-12-27T00:01Z checked: Compare an unsent request, a known refusal, a lost answer and completion through the Kit caller. Check delivery counts with a control on the earlier revision and record where the public result changes.
- 2026-12-27T00:02Z The no-process-number control buffered an input but delivered none. Both versions returned unavailable. Each passed ten cases and closed all thirteen in-memory helpers.
  - Replay build/t1854/replay. Notes explain the private caller’s status reset and how to distinguish today’s observation from the earlier result. Trusted launch identification and group actions stay with T1151.
- 2026-12-27T00:02Z checked: Follow the next reading with the original copy present, absent or replaced. Check for automatic retries and stale actions, including a late response after a different selection. Provide a bounded replay and state the remaining limits.
- 2026-12-27T00:03Z Coordinator verified that the private caller matched T1812, read the recorder, ran the isolation checks and replayed both revisions. The logs matched apart from lock timing. Each lost reply had one delivery and no retry after reconnect.
- 2026-12-27T00:03Z done

## Result

All ten cases passed on each revision. Kit 3b47780c0 distinguished a lost reply from a request never sent. The private caller lost the earlier status when a selection became invalid. Validate a new choice first and retain the result separately from current activity. T1151 still owns live launch identity and group actions.
