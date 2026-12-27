---
id: T2142
title: Software — Share the listing writer between the importer and its tests
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T17:07Z
parent: T2069
---

## Goal

Prepare the first reusable import step in Software. Replace the copy of the publication transaction in the index test with one implementation beside the existing schema. Use the current schema, resolver, locale and architecture key. Keep performance variants in T2116 separate.

Work in a private draft against generated data. No helper launch, downloads, service, installed app or UI changes.

## Done when

- [ ] Run the existing index checks against the shared writer. Exercise a complete replacement, a failure partway through and two independent catalogs. Show what both readers observe.
- [ ] Leave a reviewable patch and replay. Identify the exact handoff from a completed import, including who rejects stale work. Do not choose a new storage layout or refresh policy.
