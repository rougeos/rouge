---
id: T1129
title: Settings — Keep incomplete storage totals distinct from complete readings
status: in-progress
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T00:20Z
parent: T802
---

## Goal

D526 allows an administrator to see a total for each other account. Everyone else gets one combined amount, even when the reading is incomplete.

The current accounting model accepts only a number for that total. Check whether it can represent a partial reading without revealing account details or retaining an earlier administrator result.

Use generated answers and keep the service contract with OS T803. Keep the existing design round separate.

## Done when

- [ ] Trace the account totals in storageReport and the T802 sample. Give OS T803 any gaps or questions on its reply. Keep this exercise separate from choosing an interface for OS.
- [ ] Use generated whole, partial and missing readings. Check an ordinary answer directly after an administrator answer. Make sure an incomplete amount cannot be mistaken for the whole, counted twice or silently reported as zero.
- [ ] Review any nonvisual correction with Apps and verify both Linux targets before landing. Coordinate visible changes in T802 and check the live service once T803 provides it.

## Log

- 2026-12-24T00:19Z started: Tracing Other People from the T802 sample to storageReport. Comparing full, incomplete and unavailable readings on generated data only, keeping T803’s choice of service reply open.
- 2026-12-24T00:20Z The current calculation accepts a whole number and optional account rows. The T802 sample uses an independent type. Its missing-figures example sets Other People to undefined and skips the People group.
  - Comparing same-value replies after a change of role. A partial amount needs its own representation so a measured subtotal of zero cannot appear as a whole zero.
