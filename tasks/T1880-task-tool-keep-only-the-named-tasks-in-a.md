---
id: T1880
title: Task tool — Keep only the named tasks in a single agent’s listener
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T00:57Z
parent: T1878
---

## Goal

One agent watching one task currently holds every task in memory. T1878 measured 50.09 MiB versus 23.91 MiB after ten passes on 1,879 generated files. There were 49 listeners watching individual tasks during the check.

Filter by the normalized task numbers before reading files for a listener that names only tasks. Keep the full scan for area and mixed subscriptions. Keep discovering renamed files and preserve the listener’s record. The other board commands must still see the same files.

## Done when

- [x] Prove the reader skips unrelated contents for one and several named tasks. Compare replies, unread messages, quiet, completion, unreadable files, renames and rollback. Run the board tests and report the actual memory change.
- [x] Check mixed and area subscriptions, including a new task and an owner reply. Tell coordinators when their existing listeners will pick up the fix. Do not interrupt active watches.

## Log

- 2026-12-27T00:55Z assigned: kit-coordinator
- 2026-12-27T00:55Z started
- 2026-12-27T00:57Z checked: Prove the reader skips unrelated contents for one and several named tasks. Compare replies, unread messages, quiet, completion, unreadable files, renames and rollback. Run the board tests and report the actual memory change.
- 2026-12-27T00:57Z checked: Check mixed and area subscriptions, including a new task and an owner reply. Tell coordinators when their existing listeners will pick up the fix. Do not interrupt active watches.
- 2026-12-27T00:57Z done

## Result

On main. A listener that names tasks and no area reads only those files; with an area it reads the whole board as before.

Measured on a copy of the board: 48 MB a listener before, 22 MB after.

A new test puts a pipe among the task files, on which any reader would stand still: green with the change, red without it. It also renames a named task's file, and shows that a listener with a task and an area still hears of a new task. All 66 tests of the tool pass.

Listeners that run keep the old code until they start again, which each does at its next message. None was interrupted.
