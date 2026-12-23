---
id: T641
title: Files needs an atomic rename operation that never replaces another item
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T06:13Z
parent: T638
---

## Goal

The owner chose a reusable Kit operation for Files in T638. JavaScript rename can replace an existing item.

Given an open directory and two entry names, rename one entry only if the destination is free. For example, renaming a.txt to b.txt when b.txt exists must preserve both, even if b.txt appeared during the request.

OS confirmed renameat2 with RENAME_NOREPLACE in a real account. Preserve Linux filename bytes. Keep app permissions and report unsupported filesystems without a replacement fallback.

## Done when

- [ ] Give Apps a narrow operation and an error contract for collisions, missing sources and unsupported filesystems. No new service.
- [ ] Check both file and folder renames, concurrent creation, byte names and conflicts on Linux without touching real user data.
- [ ] Land and tell Apps the interface and commit for T635.
