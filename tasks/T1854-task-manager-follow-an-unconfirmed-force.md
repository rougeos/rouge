---
id: T1854
title: Task Manager — Follow an unconfirmed Force Quit through a new reading
status: in-progress
owner: Activity reader agent
area: apps
created: 2026-12-26
updated: 2026-12-27T00:00Z
parent: T506
---

## Goal

T1812 supplied its own outcomes. Kit T1809 now distinguishes a request never sent from one whose reply was lost. Check what a caller learns through the public one-start function. Use a recording test double and generated launch readings only.

Do not use a running app, a desktop service or a real system helper. Keep the trial private. The group action and its launch identities still belong to Kit T1151.

## Done when

- [ ] Compare an unsent request, a known refusal, a lost answer and completion through the Kit caller. Check delivery counts with a control on the earlier revision and record where the public result changes.
- [ ] Follow the next reading with the original copy present, absent or replaced. Check for automatic retries and stale actions, including a late response after a different selection. Provide a bounded replay and state the remaining limits.

## Log

- 2026-12-26T23:58Z started
- 2026-12-26T23:59Z Found the comparison point. 3b47780c0 is a merge, with ddfccb4db the main parent. forceQuit and apps.runs use the same call shape. Family teardown now considers whether the helper started.
  - Before running a case I will require a private inert marker as the only helper candidate, replace spawn with an in-memory recorder and deny subprocesses in the test process.
- 2026-12-26T23:59Z Both archived revisions passed the preflight with zero calls. Node denied children, workers, native add-ons, network and file writes. The only matching helper candidate was a private empty 0400 file. The process boundary is locked to an in-memory units recorder before importing Kit.
- 2026-12-27T00:00Z Prepared the public-call and follow-up reading cases. The Mac pressure guard deferred the first trial before the comparison started. No request was issued.
