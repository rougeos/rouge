---
id: T1878
title: Apps — Measure how much a single task watch keeps in memory
status: in-progress
owner: Apps measurement agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:48Z
parent: T1873
---

## Goal

A task listener held about 50 MiB in T1873. Measure how much of that comes from reading unrelated tasks. Compare an isolated one-task watch with the current reader on generated examples. Keep live subscriptions and the shared tool untouched.

## Done when

- [ ] Measure the unchanged reader against a small isolated alternative. Confirm that owner replies, unread design notes and task updates are still delivered in the same order. State what remains untested.
- [ ] Give the tool’s coordinator the result and the limits. Leave no extra waits running.

## Log

- 2026-12-27T00:48Z started
- 2026-12-27T00:48Z The listener fills its cache before checking the requested IDs. I am comparing those passes in short separate processes on an isolated generated board, retaining the same event ordering and marks.
