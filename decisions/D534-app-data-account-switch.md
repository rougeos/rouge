---
id: D534
title: Allow changes to app data by account
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D525]
specs:
  - specs/16-files-app.md
  - specs/17-first-party-apps.md
---

# Allow changes to app data by account

Remember an off-by-default switch on each account’s Settings page. Administrators can change it for any account, and other people can turn it on for themselves after the system confirms an administrator’s password.

**Status** — Decided on 26 December 2026 by the owner in T1115 and T1607.

## Context

Someone may need to repair their own saved app state. With a switch limited to administrators’ own accounts, helping another user would require giving them a broader role.

## Options considered

Limit changes to an administrator’s account, let an administrator set the option for another account, or also allow the account holder to request it with administrator confirmation.

## Why

The owner pointed out that a user could get stuck with the first option. They chose the account page for both the personal and administrative actions.

## Consequences

Anyone can turn the switch off for their own account. The system handles confirmation for a non-administrator enabling it. The setting persists for the selected account. It never gives someone access to another person’s files. Files still warns before showing app data in either mode.

## Relationship to earlier decisions

This refines [D525](D525-show-app-data.md). The owner expanded the initial answer to T1115 the same day. Nothing else in D525 is superseded.

## Specifications

See [The Apps location](../specs/16-files-app.md#apps-location-under-review) and [Settings](../specs/17-first-party-apps.md#storage-in-settings).
