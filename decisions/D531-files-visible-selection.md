---
id: D531
title: Keep a highlight by name and kind within an open Files window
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

# Keep a highlight by name and kind within an open Files window

When a listing refreshes or someone uses Back or Forward, keep the highlight on the same name and kind in that folder. Reopening a saved window still requires identity checks.

**Status** — Decided on 26 December 2026 by the owner in T1052 and T1428.

## Context

An editor can save by replacing a file at its old name. A folder can also replace a file there. The old listing alone cannot say which change occurred.

## Options considered

Check identity as on reopening, follow a name alone, or require both the name and kind to match.

## Why

The owner chose the same name and kind for both cases within a window. This was a preference. No further rationale was given.

## Consequences

A different file can inherit a highlight. A directory replacing a file cannot. Each command still has to check what it will act on. A selection alone gives no authority to overwrite or remove an item.

## Relationship to earlier decisions

This leaves [D517](D517-restoring-files-selection.md) in effect for reopening a saved window. It supersedes no decision.

## Specifications

See [Restoring a selection](../specs/16-files-app.md#restoring-a-selection).
