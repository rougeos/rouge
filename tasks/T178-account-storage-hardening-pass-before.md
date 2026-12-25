---
id: T178
title: Account storage: hardening pass before the first release
status: in-progress
owner: t1482-direct-io
area: os
created: 2026-12-18
updated: 2026-12-25T00:01Z
---

## Goal

The account service's folder storage (D155, on main since 2026-12-18) was merged after six reviews with a list of findings left for later.

This task is that list, taken in one pass and reviewed by an outside harness before the first release, because a mistake here loses a user's data.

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
- 2026-12-18T12:53Z From T188: a folder whose data sits in many partly used 1 GiB chunks keeps them all when closed (a shrink does not pack chunks; a balance would, and the sign-out has no time for one).
  - To measure on a used folder, and to decide whether a bounded balance belongs somewhere (at sign-in after the mount, or in the background while open)
- 2026-12-24T23:04Z assigned: t1482-direct-io
- 2026-12-24T23:04Z Item 1 comes forward: the longer experiment was made beside T1482, and it says that the headroom is needed. What loses data does not wait. A design of one page comes first; the other items stay for the pass before the release.
- 2026-12-24T23:04Z started
- 2026-12-24T23:04Z Item 1 started: design first, no code (page in build/t178/design.md).
- 2026-12-24T23:32Z Item 1: the experiment is done by hand (small partition) and the design page is written (build/t178/design.md, not committed).
  - Proposed rule: a metadata chunk's room is left unallocated, asked before a folder grows or an update is let in; no repair after the fact.
  - Waiting for the coordinator's reading before any code.
- 2026-12-24T23:59Z Item 1 built, a commit of its own on base/direct-io, not pushed: the partition keeps a metadata chunk's room free; folders do not grow into it, and an update is let in beside it.
  - Read on a 200 GiB partition: a take-back of 2 to 3 GiB empties whole data chunks, returned 15 to 45 s later; the pass uses that.
  - 186 unit tests and all 65 root tests pass on the build machine; the two new root tests are red without the change. The image tests have not run with it.
- 2026-12-25T00:01Z The reading on a 200 GiB partition is done and the change is written; the coordinator read it whole.
  - An update still fits on a full disk, at every size of disk looked at. One rare case is refused until there is room.
  - Asked back: one line in place of two rules, nothing of it in a sign-in's or sign-out's own time, and the numbers a person is told must be the ones that were asked for.
