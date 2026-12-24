---
id: D519
title: Explain disk usage in Settings
status: refined
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D526]
refines: []
specs:
  - specs/17-first-party-apps.md
---

# D519 — Explain disk usage in Settings

Settings will show what uses storage, including apps, files and users.

**Status** — Decided on 2026-12-23 by the owner in T802. The owner refined this in [D526](D526-storage-by-account.md) on 2026-12-24 UTC, limiting individual totals for other accounts to administrators.

## Context

A capacity figure alone leaves a person guessing where the space went. An app can share a runtime and leave saved data behind after removal.

## Options and rationale

The owner asked to understand what takes space by app, file and user. The layout, sources and any cleanup actions remain open.

## Consequences

Settings needs measurements from the system and a way to distinguish shared space from individual totals. Seeing another account’s usage need not reveal its contents. [D526](D526-storage-by-account.md) settles who can see individual totals in T805.

This supersedes no earlier decision.

## Specification

See [Storage in Settings](../specs/17-first-party-apps.md#storage-in-settings).
