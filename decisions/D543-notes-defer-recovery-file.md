---
id: D543
title: Defer a second recovery file for Notes
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/17-first-party-apps.md
---

# Defer a second recovery file for Notes

For now, keep a rejected edit in memory and guard ordinary close while it is unsaved. Defer a separate recovery file.

**Status** — Decided on 26 December 2026 by the owner in T977.

## Context

A rejected database write can leave an edit that exists only in the editor. An unexpected exit can lose it.

## Options considered

Keep the edit available for retry in the current session, or also attempt a private recovery file after a failed write.

## Why

The owner wanted to limit the work on database failure at this stage because the whole app depends on reactive SQLite data.

## Consequences

A forced exit can still lose an unsaved edit. Preserve the existing safeguards against silent loss during normal use. A second file would hold private text and could fail on the same disk.

## Relationship to earlier decisions

[D501](D501-restoring-work-in-apps.md) still applies to saved work. This narrows the current failure handling without deciding future recovery storage.

## Specifications

See [Notes](../specs/17-first-party-apps.md#notes).
