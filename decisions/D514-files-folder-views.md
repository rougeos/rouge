---
id: D514
title: Files offers large icons, a list and columns
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/16-files-app.md
---

# Files offers large icons, a list and columns

Files will offer large icons, a list and columns for browsing a folder. In icon view, Files arranges the items automatically. A person cannot place individual icons at arbitrary positions.

**Status** — Decided on 2026-12-23 by the owner (T775).

## Context

The first Files window shows a folder as a list. The owner asked for two more ways to browse the same files.

## Options and rationale

The owner chose to keep the list and add large icons and columns. For icons, the owner explicitly ruled out the free placement available in Finder. This was a product preference. No further reason was given.

## Consequences

The arrangement can change when the window changes size. People cannot use hand-placed groups of icons to organize a folder. Files has no icon coordinates to restore.

The toolbar, grid spacing, column interactions and scope of saved preferences are open. This decision leaves the existing list in place and supersedes no earlier decision.

## Specification

See [Folder views in Files](../specs/16-files-app.md#folder-views).
