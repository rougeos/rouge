---
id: D540
title: Let people start app updates while using the computer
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

# Let people start app updates while using the computer

Start automatic updates only when the computer or the affected apps are idle. Offer Update Now and ask for confirmation if continuing requires closing any apps.

**Status** — Decided on 26 December 2026 by the owner in T1338.

## Context

Automatic scheduling can put off an update a person wants immediately. Some updates can be staged without interrupting work.

## Options considered

Show only the automatic job’s progress, or allow a manual request even while the normal idle condition is unmet.

## Why

The owner wants a person to be able to update anyway and to know when that will close apps.

## Consequences

The Store needs to know which apps must close before committing to that step. Keep a running job visible and avoid a duplicate installation. Exact idle thresholds, coordination with a running job and interruption handling still need design.

## Relationship to earlier decisions

This describes the manual choice alongside [D170](D170-seamless-app-updates.md). The seamless restart protocol remains open in Q165.

## Specifications

See [Installing and updating apps](../specs/17-first-party-apps.md#installing-and-updating-apps).
