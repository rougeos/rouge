---
id: T1009
title: Settings — Recover a Default Apps invitation after the list fails to load
status: done
owner: Settings defaults agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:05Z
parent: T645
---

## Goal

Use the public T999 calls with a controlled host in an isolated rehearsal. A slow disk, an unavailable reader or an error should leave the requested type available for retry. A failed list cannot establish whether a type has a handler.

## Done when

- [x] Check invitations before, during and after list reads. Distinguish a timeout or sandbox refusal from a failed read, a missing saved app and a successful empty answer.
- [x] After a failed refresh show no stale choice, preserve the intended selection and recover on retry. Confirm one list read per attempt, no lookups per query, no stale delivery, no launch and no preference write.

## Log

- 2026-12-23T20:02Z started
- 2026-12-23T20:02Z Reproduced both failure modes with unmodified public T999 readers and T1006. Keeping the previous list exposed an old explicit choice while refreshing and after timeout. Substituting an empty list started a third, unnecessary detail read and let unknownKind replace the list failure.
- 2026-12-23T20:03Z The gated controller passed 16 attempts with 16 list calls. Twenty-four query changes added no lookups. Invitations during loading, retry after failure, stale list and detail answers, manual selection and unmount all passed. No row or detail was exposed on a non-ready render. Checking an older host and repeated mount effects next.
- 2026-12-23T20:04Z React Strict Mode replay initially doubled the first list call. Reusing the pending promise for the same attempt restored one read. An absent host method returned a failed state and recovered after retry. Three repeated runs had 16 list reads, 9 requested details and no extra reads for 24 query changes each. No native launch or preference write.
  - The public readers supplied every required answer. They do not accept cancellation. Suppress repeated retries during a pending read or coalesce refreshes, since retiring the UI result alone cannot stop native work. No change to shipped code.
- 2026-12-23T20:04Z checked: Check invitations before, during and after list reads. Distinguish a timeout or sandbox refusal from a failed read, a missing saved app and a successful empty answer.
- 2026-12-23T20:04Z checked: After a failed refresh show no stale choice, preserve the intended selection and recover on retry. Confirm one list read per attempt, no lookups per query, no stale delivery, no launch and no preference write.
- 2026-12-23T20:04Z blocked: Waiting for Apps review of the isolated rehearsal. Production integration stays with T645.
- 2026-12-23T20:05Z unblocked: I replayed the three runs and read both output streams. The control reproduced stale choices and the extra read. The revised controller shared the Strict Mode request.
- 2026-12-23T20:05Z done

## Result

Each run made 16 list calls for 16 attempts. None of the 24 searches made another request. An unavailable list exposed no earlier choice, and the invitation worked on retry.

The host supplied controlled answers through the real Kit JavaScript readers. T1012 connects the Settings controller to those calls. Installed checks stay in T645.
