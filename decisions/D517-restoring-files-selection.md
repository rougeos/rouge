---
id: D517
title: Restore a selection only for the same item at the same location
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

# D517 — Restore a selection only for the same item at the same location

When Files reopens a window, highlight a saved item only if Files can recognize it at its saved location. Clear the highlight when uncertain.

**Status** — Decided on 2026-12-23 by the owner in T739.

## Context

In T737, a different item took the place of a selected file before Files reopened. Reusing the saved name highlighted the replacement, even when the new item was a folder.

## Options and rationale

Matching the name alone would keep the existing behavior. Checking the name and kind would still highlight a different file of the same kind. The owner chose “Highlight only the same item at that location. Clear the highlight if unsure.”

## Consequences

An edit in place can keep the highlight. A normal save that replaces the file can lose it. So can an older saved window without enough information to recognize the item. The folder and the rest of the window’s work remain recoverable.

Checking many items takes time. T740 measured about 127 ms of extra work for 12,000 entries on a warm Linux filesystem. T785 must measure the effect on reopening. The decision specifies no particular filesystem identifier.

This resolves Q516 and supersedes no earlier decision.

## Specification

See [Restoring a selection in Files](../specs/16-files-app.md#restoring-a-selection).
