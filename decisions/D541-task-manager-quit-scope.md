---
id: D541
title: Quit one running copy or the whole app group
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

# Quit one running copy or the whole app group

Keep one expandable Task Manager row per app. Quit and Force Quit can apply to the displayed group or to an individual running copy in it.

**Status** — Decided on 26 December 2026 by the owner in T1148.

## Context

One usage total can represent several launches of an app. A person might want to quit only the one that stopped responding.

## Options considered

Always act on the whole group, list every copy separately, or expand a group for individual actions.

## Why

The owner chose the expandable group with both scopes. No further reason was given.

## Consequences

Show how many copies a group action affects. The desktop must check the selected launches in the current account again when acting. Exclude new launches. Normal Quit lets apps handle unsaved work. Force Quit warns first.

## Relationship to earlier decisions

The usage counters in [D523](D523-task-manager-delivery.md) stay read-only. The actions run through the desktop separately. Other Task Manager features remain open in Q503.

## Specifications

See [Task Manager](../specs/17-first-party-apps.md#task-manager).
