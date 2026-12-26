---
id: T1621
title: Accounts: a folder opens again when its last seconds were lost in a power cut
status: in-progress
owner: t1482-agent
area: os
created: 2026-12-26
updated: 2026-12-26T14:45Z
blocked: Waiting for the coordinator's go on the half page; no code yet.
parent: T1482
---

## Goal

After a power cut, a person can always sign in, even when the last seconds of their folder cannot be read back.

A folder keeps a short record of what was written last. After a power cut that record is played back at the next sign-in. If it is damaged, the folder does not open today, although the files are there, and nobody but us could repair it.

It is very rare. A reading of the code on 2026-12-26 found an order of events that could bring it about, and a worn disk could too.

The way: when a folder does not open for this reason and for no other, the record is set aside once, the folder opens as it was a few seconds before the cut, and the person is told that the last changes may be missing.

## Done when

- [ ] A test damages the record of a folder, and the next sign-in opens it and says that something may be missing
- [ ] A folder that does not open for any other reason is left as it is, untouched
- [ ] Nothing is set aside without a copy or a line in the system's log that says what was done

## Log

- 2026-12-26T12:29Z started
- 2026-12-26T12:29Z Tried by hand on a loop file system: a folder's log that cannot be played back can be told from other failures and set aside, and the file system then mounts. The half page goes to the coordinator; no code yet.
- 2026-12-26T14:09Z Waits for the tests of the change before it (T1482) on the loaded build machine; its half page comes after that.
- 2026-12-26T14:42Z blocked: Waiting for the coordinator's go on the half page; no code yet.
- 2026-12-26T14:45Z started
