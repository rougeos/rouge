---
id: D523
title: Ship Task Manager with the desktop
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/17-first-party-apps.md
---

# Ship Task Manager with the desktop

Task Manager ships with the desktop and reads CPU and memory use for the signed-in account’s running apps directly. This is read-only.

**Decided on 2026-12-23 by the owner in T787.**

## Context

The session manager already keeps resource counters for this account’s apps. A single app can have several units. Kit can read the counters from the session and group them by desktop entry for display (T788).

## Options and rationale

Apps proposed shipping with the desktop because the session can read the counters without adding a service. A separately updated Flatpak would need a limited, read-only feed from the desktop.

The owner chose the first option in T787 on 2026-12-23.

> Ship with the desktop and read this account’s app usage directly.

The owner gave no additional reason.

## Consequences

Task Manager updates with the desktop. It can show readings without a new service. An app name groups measurements for display and confers no authority over the app. A missing counter stays unknown.

The decision grants no access to other accounts or control over running apps. Which other processes to show and which actions to offer remain open in Q503.

## Relationship to earlier decisions

This resolves Q518 and supersedes no decision. See [first-party apps](../specs/17-first-party-apps.md), the [Apps plan](../specs/apps-plan.md) and [Q503](../specs/open-questions.md).
