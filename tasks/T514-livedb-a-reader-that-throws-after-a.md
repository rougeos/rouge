---
id: T514
title: LiveDb: a reader that throws after a commit makes a saved write look failed
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T14:02Z
---

## Goal

Found while fixing T509, not changed there: after a write commits, the live database tells its readers, and a reader that throws stops the others and throws to the writer. So a write that was saved looks failed to its caller, who may then write it again.

T394 removed exactly this for a refresh that fails; a reader that throws is the same case by another door. The readers today are React's, which do not throw, so no app is known to be affected.

After a rollback the readers are already told inside a guard (T509): a reader that throws is reported and the rest are still told.

## Done when

- [ ] After a commit, a reader that throws does not reach the writer and does not stop the other readers from being told; it is reported once
- [ ] A test: a throwing reader, a write that commits, the caller sees success and every other reader is told; the existing tests unchanged
