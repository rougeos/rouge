---
id: T1697
title: Store — Refresh search results without replacing a good catalog on failure
status: queued
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T14:57Z
parent: T508
---

## Goal

D538 keeps searchable listings across starts. A first import trial held every listing in memory. Feed a local SQLite index in small batches while leaving the previous complete catalog searchable. Start with the generated rows from T1003. Keep the input independent of which reader supplies them.

Reuse the Store’s selection of exact builds. Only a current enabled source can publish. An app shown in an offline result still needs a current offer to install.

## Done when

- [ ] Compare full source and branch matches with the existing Store reader. On reopening, show the last complete listings before another import. A failed refresh and a successful empty catalog must have different effects.
- [ ] Keep a second reader live during replacement. Cancel midstream, switch source revisions, disable and remove a source, and verify that no late reply or half-written catalog appears. Keep other sources intact.
- [ ] Measure memory, publication time and search availability with generated listings. Report what remains for Kit, actual source access and both installed targets.
