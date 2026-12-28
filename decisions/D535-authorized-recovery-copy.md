---
id: D535
title: Let a recovery copy finish from the file already opened
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D525]
specs:
  - specs/16-files-app.md
---

# Let a recovery copy finish from the file already opened

After a person authorizes a copy out of saved app data, let it finish reading the original open file even if the app is removed or reinstalled.

**Status** — Decided on 26 December 2026 by the owner in T1155.

## Context

A person may be recovering the last copy of a document. App removal can start while that copy is still running. The final progress report can even arrive after the destination exists.

## Options considered

Stop a pending copy when the installation changes, or let the existing operation finish from its original source.

## Why

The owner chose to let the authorized copy finish. No further reason was given.

## Consequences

Removal may complete before the document appears. The existing view closes on the change. Never reopen the source by name in a replacement installation. A new copy requires a fresh confirmation. A name collision must leave the destination untouched.

## Relationship to earlier decisions

This refines [D525](D525-show-app-data.md) and leaves [D520](D520-files-app-removal.md) in effect. It gives no new right to browse after removal.

## Specifications

See [The Apps location](../specs/16-files-app.md#apps-location-under-review).
