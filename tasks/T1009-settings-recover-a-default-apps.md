---
id: T1009
title: Settings — Recover a Default Apps invitation after the list fails to load
status: in-progress
owner: Settings defaults agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:02Z
parent: T645
---

## Goal

Use the public T999 calls with a controlled host in an isolated rehearsal. A slow disk, an unavailable reader or an error should leave the requested type available for retry. A failed list cannot establish whether a type has a handler.

## Done when

- [ ] Check invitations before, during and after list reads. Distinguish a timeout or sandbox refusal from a failed read, a missing saved app and a successful empty answer.
- [ ] After a failed refresh show no stale choice, preserve the intended selection and recover on retry. Confirm one list read per attempt, no lookups per query, no stale delivery, no launch and no preference write.

## Log

- 2026-12-23T20:02Z started
