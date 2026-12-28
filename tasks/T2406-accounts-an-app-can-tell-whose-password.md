---
id: T2406
title: Accounts: an app can tell whose password an administrator still knows
status: done
owner: t1897-show
area: kit
created: 2026-12-28
updated: 2026-12-28T16:00Z
parent: T1830
---

## Goal

Settings' page for passwords tells a person that an administrator set their password or has their recovery key, and that it is time to change it.

The accounts service already says so of the person's own account alone, and says when it does not know yet. The framework's reading of the list leaves it out.

Asked for by the apps coordinator for the Settings app (T498, T1825). Nothing in today's images needs it.

## Done when

- [x] An app reads of the person's own account whether an administrator knows its password and whether one knows its recovery key, each apart from the other; of the others nothing is said
- [x] What is not known yet is told apart from no entry, with the service's own examples

## Log

- 2026-12-28T14:48Z started
- 2026-12-28T14:50Z Pushed kit/t2406-accounts-known: OwnAccount has isPasswordKnownToAdministrator and isRecoveryKeyKnownToAdministrator (true, false, or undefined for not known), read from one's own row. accountsList tests 25/25, both faults seen red.
  - The kit's copy of the service's examples and interface is not changed: it must equal os/accounts on the same tree, so it changes with the base's branch; the test uses the service's values inline.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T16:00Z checked: An app reads of the person's own account whether an administrator knows its password and whether one knows its recovery key, each apart from the other; of the others nothing is said
- 2026-12-28T16:00Z checked: What is not known yet is told apart from no entry, with the service's own examples
- 2026-12-28T16:00Z done

## Result

On main with the 63rd build. An app reads of the person's own account whether an administrator knows its password, and whether one knows its recovery key; not known yet is told apart.
