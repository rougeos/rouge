---
id: D518
title: Show transfer speeds in Files
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# D518 — Show transfer speeds in Files

Show how fast data is moving in the progress dialogs for copying and moving files.

**Status** — Decided on 2026-12-23 by the owner in T797.

## Context

Several transfers can run at once. A move within a volume may need only a rename. A copy can move many bytes over time.

## Options and rationale

The owner specifically asked to see speeds. The suggestion to try collapsed progress, individual windows and a combined window leaves the presentation open.

## Consequences

Files needs byte counts and a clock. A rename that transfers no data has no meaningful speed. Showing the same operation twice must never add its rate twice.

This supersedes no earlier decision. T799 asks what happens when Files quits.

## Specification

See [Copy and move progress](../specs/16-files-app.md#copy-and-move-progress).
