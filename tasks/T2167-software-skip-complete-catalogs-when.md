---
id: T2167
title: Software — Skip complete catalogs when reopening the app
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T18:57Z
parent: T2069
---

## Goal

Apply D557 to the T2148 importer. A successful catalog can have zero listings. On reopening Software, distinguish that case from a missing file or a read that stopped early.

Try it in a private copy with generated catalogs. Keep the storage choice open. T2069 covers installed access and timing.

## Done when

- [ ] Two readers share one import on a change. Reopening a complete catalog, including an empty one, starts no XML read. A search starts none either. Check each part of the key separately.
- [ ] Reopen after cancellation, a partial reply or a failed publication. No false completion can hide a needed retry. Keep the other sources intact. Supply a small replay and the measured read counts.

## Log

- 2026-12-27T18:57Z started
