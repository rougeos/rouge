---
id: T1632
title: Apps: small writes succeed even when the disk is full
status: in-progress
owner: t1632-small-writes
area: os
created: 2026-12-26
updated: 2026-12-26T12:54Z
parent: T1207
---

## Goal

An app can always save something small, also when the person's folder or the disk is full: which window is open, a setting, a line of a draft.

The owner, on 2026-12-26 in T1207: "Are there other ways we could ensure that we always have a little bit of buffer space for the DB so that small writes never fail?"

Today there is no such room. When the disk is full, an app's database cannot write, and Files cannot even open a window.

First a trial of the ways, on a file system like the one a person's folder has, with its history (snapshots) going on. Then one way, with what it costs and who builds it: the base, or the framework that opens every app's database.

## Done when

- [ ] Each way tried on a full folder and on a full disk, with a snapshot taken in between: how many small writes succeed
- [ ] One way recommended, with its cost in room and time and who builds it
- [ ] Apps and Kit have the answer for T1207

## Log

- 2026-12-26T12:05Z assigned: t1632-small-writes
- 2026-12-26T12:05Z started
- 2026-12-26T12:06Z Read the folder, sizing and framework code. Plan: a throwaway rig (outer btrfs, NOCOW image, inner btrfs as a folder), writes through node:sqlite at the OS's Node version.
- 2026-12-26T12:26Z First finding (tried): today's way on a full folder does not only fail, the process dies with SIGBUS at its first write (WAL's shared-memory file); opened on a full folder it gets a disk I/O error. Running the matrix of ways.
- 2026-12-26T12:42Z Waiting on the shared build lock in the Linux machine (load above 70); runs are queued in short batches.
- 2026-12-26T12:54Z Matrix of ways running in short batches; the machine is very loaded, so it takes a while. Seen so far (tried): without WAL's shared memory (rollback journal) the full folder answers 'database or disk is full' for all 1,000 writes, no crash.
