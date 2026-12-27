---
id: T2030
title: Software — Bound obsolete search listings across catalog replacements
status: queued
owner: apps-catalog-storage
area: apps
created: 2026-12-27
updated: 2026-12-27T11:29Z
parent: T892
---

## Goal

D538 keeps the searchable catalog on disk. Changing a catalog mark changes its key. Search already skips obsolete keys. Check what a publisher using the current schema retains across many successful replacements, a failed replacement and a restart.

Use a small generated database with two independent sources in a private trial. Distinguish the existing test writer and the T1725 experiment from a production importer. Leave T508 and the product unchanged.

## Done when

- [ ] Measure rows, catalog keys and SQLite pages after repeated changes and a reopen. Compare the current test writer with one transaction that replaces obsolete entries for the same source and preserves unrelated sources and languages. Record the limits of that comparison.
- [ ] A failed or late replacement cannot displace the current catalog. Exercise two readers, a source with a similar name, a saved page and a late press. Preserve T1727 and T1964 source checks. Report a replay and any remaining decisions before connecting an importer.
