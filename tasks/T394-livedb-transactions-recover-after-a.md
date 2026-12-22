---
id: T394
title: LiveDb transactions recover after a failed begin and distinguish a failed refresh from a failed write
status: queued
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T03:31Z
parent: T392
---

## Goal

A persistent app needs to know whether an edit committed before it offers to retry. Source review of LiveDb.transaction found two cases to check.

- If BEGIN IMMEDIATE throws, depth was already incremented. The next transaction can take the nested path without starting a transaction.
- If a subscribed read throws in publish after COMMIT, the catch tries to roll back a completed transaction. A caller could retry an edit already saved.

A small test can fail the first begin, then write and throw in the next transaction. Separately, make a subscribed read fail on refresh after a successful write.

## Done when

- [ ] The next transaction after a failed begin rolls back cleanly on error and later edits publish normally.
- [ ] A failed refresh after commit leaves a single saved change and no rollback attempt, with a clear result for the caller.
