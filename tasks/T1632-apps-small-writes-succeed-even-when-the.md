---
id: T1632
title: Apps: small writes succeed even when the disk is full
status: in-progress
owner: t1632-small-writes
area: os
created: 2026-12-26
updated: 2026-12-26T14:47Z
parent: T1207
---

## Goal

An app can always save something small, also when the person's folder or the disk is full: which window is open, a setting, a line of a draft.

The owner, on 2026-12-26 in T1207: "Are there other ways we could ensure that we always have a little bit of buffer space for the DB so that small writes never fail?"

Today there is no such room. When the disk is full, an app's database cannot write, and Files cannot even open a window.

First a trial of the ways, on a file system like the one a person's folder has, with its history (snapshots) going on. Then one way, with what it costs and who builds it: the base, or the framework that opens every app's database.

## Done when

- [x] Each way tried on a full folder and on a full disk, with a snapshot taken in between: how many small writes succeed
- [x] One way recommended, with its cost in room and time and who builds it
- [x] Apps and Kit have the answer for T1207

## Log

- 2026-12-26T12:05Z assigned: t1632-small-writes
- 2026-12-26T12:05Z started
- 2026-12-26T12:06Z Read the folder, sizing and framework code. Plan: a throwaway rig (outer btrfs, NOCOW image, inner btrfs as a folder), writes through node:sqlite at the OS's Node version.
- 2026-12-26T12:26Z First finding (tried): today's way on a full folder does not only fail, the process dies with SIGBUS at its first write (WAL's shared-memory file); opened on a full folder it gets a disk I/O error. Running the matrix of ways.
- 2026-12-26T12:42Z Waiting on the shared build lock in the Linux machine (load above 70); runs are queued in short batches.
- 2026-12-26T12:54Z Matrix of ways running in short batches; the machine is very loaded, so it takes a while. Seen so far (tried): without WAL's shared memory (rollback journal) the full folder answers 'database or disk is full' for all 1,000 writes, no crash.
- 2026-12-26T13:51Z Tried so far on a full folder: a 1 or 4 MB reserve file with WAL kept in memory (exclusive locking) takes 1,000 of 1,000 writes, also with a snapshot and on a full disk, but only about 300 while another program keeps filling (700 with 16 MB). A NOCOW preallocated database in a place without history takes 1,000 of 1,000 with a snapshot; the same inside data/ dies at the first write after a snapshot.
- 2026-12-26T14:16Z Cost in the ordinary case (tried): WAL about 0.01 ms a write, rollback journal 20 to 40 ms, so the journal is out. With only the disk full and room left in the folder, every way takes all writes. Cut tests being rerun one at a time.
- 2026-12-26T14:17Z Coordinator ended a run of mine that sat 13 minutes in a page fault on the full file system (state D in btrfs_reserve_data_bytes under btrfs_page_mkwrite; only SIGKILL ended it). Batches now have their own SIGKILL limit and record a process still waiting after 90 s. Checking whether a full disk alone, with no cut, brings it on.
- 2026-12-26T14:42Z Reproduced without any cut, on a full folder alone, two of two: a new process that opens a WAL database whose -wal and -shm files are already there, in a no-copy-on-write folder, does not get an error. It sits in a page fault (btrfs_reserve_data_bytes under btrfs_page_mkwrite) for more than 90 s until SIGKILL. With WAL's index kept in process memory (exclusive locking) this did not happen. The kernel there is not ours.
- 2026-12-26T14:46Z Trial finished; the one-page answer is in the task's private scratch.
  - Today's way on a full folder: SIGBUS for a running app, I/O error at start. In a no-copy-on-write folder with WAL's shared index it can hang until SIGKILL.
  - A reserve file plus exclusive locking takes 1,000 of 1,000 writes, but about 300 while another program keeps filling; it is no guarantee.
  - Recommended: a small state database in a place with no history and no copy-on-write, preallocated, index in memory (200 of 200 in each case tried). Base makes the folder, the framework does the rest.
  - First step either way: the framework stops using the shared index.
  - Not tried on our kernel. The rig's devices and mounts on the Linux machine are removed.
- 2026-12-26T14:47Z checked: Each way tried on a full folder and on a full disk, with a snapshot taken in between: how many small writes succeed
- 2026-12-26T14:47Z checked: One way recommended, with its cost in room and time and who builds it
- 2026-12-26T14:47Z checked: Apps and Kit have the answer for T1207
- 2026-12-26T14:47Z The page is read and accepted, and Apps and Kit have the answer (a small state database of its own; the shared index goes first). Left: the same four cases on our own kernel, on the test PC.
