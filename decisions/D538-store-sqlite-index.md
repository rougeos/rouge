---
id: D538
title: Reuse the Store’s search index across launches
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D557]
refines: []
specs:
  - specs/17-first-party-apps.md
  - specs/10-reactive-data.md
---

# Reuse the Store’s search index across launches

The Store keeps its search index in its SQLite database. Views follow that database as the Store refreshes the index periodically in the background.

**Status** — Decided on 26 December 2026 by the owner in T892.

## Context

A cold search over 5,407 sample listings took a median of 862 ms across twelve starts before drawing. Most of this time went to reading the catalogs.

## Options considered

Rebuild the index in memory on every launch or retain a rebuildable index between launches.

## Why

The owner chose to reuse the reactive database that backs the Store. It lets a view open from the previous index while a refresh runs.

## Consequences

A local index takes space and can be stale. Keep listings tied to their source, honor a removed source and check which build is on offer before installation. The reader and refresh interval are still open.

## Relationship to earlier decisions

This applies the existing reactive data model to catalog search. It changes no installation permissions. [D557](D557-software-streaming-reader.md) subsequently settled the reader.

## Specifications

See [Browsing Software](../specs/17-first-party-apps.md#browsing-software) and [Reactive data](../specs/10-reactive-data.md).
