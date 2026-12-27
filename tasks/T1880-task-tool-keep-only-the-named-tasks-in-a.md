---
id: T1880
title: Task tool — Keep only the named tasks in a single agent’s listener
status: queued
owner: unassigned
area: kit
created: 2026-12-27
updated: 2026-12-27T00:51Z
parent: T1878
---

## Goal

One agent watching one task currently holds every task in memory. T1878 measured 50.09 MiB versus 23.91 MiB after ten passes on 1,879 generated files. There were 49 listeners watching individual tasks during the check.

Filter by the normalized task numbers before reading files for a listener that names only tasks. Keep the full scan for area and mixed subscriptions. Keep discovering renamed files and preserve the listener’s record. The other board commands must still see the same files.

## Done when

- [ ] Prove the reader skips unrelated contents for one and several named tasks. Compare replies, unread messages, quiet, completion, unreadable files, renames and rollback. Run the board tests and report the actual memory change.
- [ ] Check mixed and area subscriptions, including a new task and an owner reply. Tell coordinators when their existing listeners will pick up the fix. Do not interrupt active watches.
