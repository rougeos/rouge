---
id: D529
title: Record transfer requests before copying or moving files
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D524]
specs:
  - specs/16-files-app.md
  - specs/10-reactive-data.md
---

# Record transfer requests before copying or moving files

A Files window schedules a copy or move by writing a request to SQLite. A separate engine carries out the work and reports its progress through the database.

**Status** — Decided on 26 December 2026 by the owner in T881.

## Context

A transfer can have several presentations and outlive the window that requested it. Files can also stop just after a destination appears, before it records completion.

## Options considered

A counter can report how many operations were interrupted. A row for each operation can also identify the two locations involved. An in-memory queue alone loses that information when Files exits.

## Why

The owner wants the interface to follow saved facts across apps. Recording the request first means there is still a record if Files crashes. The person can check where each transfer was going.

## Consequences

A failed request write cannot start a transfer. The engine needs to distinguish an unstarted request from one that might already have changed files. A missing result alone never justifies repeating a copy, replacing a destination or removing an original.

Keep the two locations until the result is confirmed or the person dismisses the recovery notice. Backups of private app data may retain old names. The owner raised automatic resumption as a possibility. Its conditions remain open.

## Relationship to earlier decisions

This refines [D524](D524-files-transfer-lifetime.md) and supersedes no decision. The engine belongs to Files. Its separation from the interface does not require a new system service.

## Specifications

See [Transfer progress](../specs/16-files-app.md#copy-and-move-progress) and [Requests that change files](../specs/10-reactive-data.md#requests-that-change-files).
