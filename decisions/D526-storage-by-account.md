---
id: D526
title: Who can see storage totals by account
status: decided
date: 2026-12-24
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D519]
specs:
  - specs/17-first-party-apps.md
---

# D526 — Who can see storage totals by account

Settings shows each person their own storage breakdown. Only administrators can see a separate total for each other account. Everyone else sees one combined total for Other People.

**Status** — Decided by the owner in T805 on 2026-12-24 UTC.

## Context

On a shared computer, the space available to one person depends in part on space used by other accounts. A total for each account also reveals something about the people who use the computer.

## Options and rationale

T805 offered three choices. Everyone could see each account’s total, only administrators could see separate totals, or everyone could see one combined amount.

The owner chose the administrator option. It lets an administrator see where the space went while a person using an ordinary account can still see how much space other people use together.

## Consequences

The system supplies the combined amount to an ordinary account without other account names, identifiers, counts or individual sizes. If the measurement is incomplete, Settings marks the total as partial without saying whose reading is missing. An administrator may receive per-account totals. Neither view lets the person browse someone else’s files.

On a computer with just one other account, the combined amount will reveal that account’s usage. Shared runtimes and system space stay separate so they count once.

This refines [D519](D519-settings-storage.md) and resolves Q520. It supersedes no earlier decision.

## Specification

See [Storage in Settings](../specs/17-first-party-apps.md#storage-in-settings).
