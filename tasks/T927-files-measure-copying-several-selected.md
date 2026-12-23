---
id: T927
title: Files — Measure copying several selected files into one folder
status: queued
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:03Z
parent: T797
---

## Goal

T848 checks one file against both displayed folders before Files queues it. When copying several selections from that same listing, a fast first copy can change the destination before the remaining requests are admitted.

Measure that risk using the current FolderCache and queue in isolation. Preserve one job per file and the original source and destination checks. Keep the two active transfer slots and never overwrite existing files.

This covers regular files within the existing Home scope. Keep the progress design, crash recovery policy and cross-volume moves separate.

## Done when

- [ ] Exercise 1, 16 and 256 selected regular files from one generated listing with a fast recipient and with a held first pair. Record admitted, completed and stale counts, requests, slot use and timing. Distinguish test doubles from real filesystem work.
- [ ] Identify where the displayed selection can be lost or delayed. Try one shared identity lookup for the selection in isolation if useful. Check replacements, conflicts, cancellation before submission and a destination changed by another writer. Report the smallest follow-up that preserves the original identity checks.
