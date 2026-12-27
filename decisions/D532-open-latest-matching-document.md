---
id: D532
title: Open the latest matching document in the chosen folder
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# Open the latest matching document in the chosen folder

When granting initial access, accept the latest regular file of the chosen type at the same name in the same folder.

**Status** — Decided on 26 December 2026 by the owner in T929.

## Context

A save can replace the underlying file between someone choosing a document and the receiving app getting access.

## Options considered

Stop on any replacement and ask the person to open again, or accept the current matching document.

## Why

The owner expects background saves by other apps and agents to be common. Repeating Open on each replacement would interrupt that work.

## Consequences

A different document can arrive under the same name. Check the folder, exact name, regular file and type at the grant. A different folder, a link or an unconfirmed match is outside this choice. Viewer access stays read-only.

## Relationship to earlier decisions

This resolves Q524 for the first grant. It supersedes no decision and does not change access after opening under D239.

## Specifications

See [Opening documents](../specs/16-files-app.md#opening-documents).
