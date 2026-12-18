---
id: T178
title: Account storage: hardening pass before the first release
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T09:08Z
---

## Goal

The account service's folder storage (D155, on main since 2026-12-18) was merged after six reviews with a list of findings left for later. This task is that list, taken in one pass and reviewed by an outside harness before the first release, because a mistake here loses a user's data.

## Done when

- [ ] Headroom for the outer file system's own bookkeeping is enforced, or shown by a longer experiment not to be needed
- [ ] A slow growth of one folder does not fail another user's sign-in with Busy
- [ ] Shutdown and a concurrent sign-in cannot interleave
- [ ] Space left set aside by an interrupted operation is found and given back
- [ ] A folder that an outside operation keeps from opening is retried, and the user is told why
- [ ] Free space is read again after a partial growth; a shrink that ran out of time says so; a commit that fails is not followed by a read of free space as if it had passed
- [ ] The user's folder is mounted noatime (asked by the file index, T144)
- [ ] Reviewed by an outside harness, merged, and checked on the lab machine

## Log

- 2026-12-18T09:08Z assigned: os coordinator
