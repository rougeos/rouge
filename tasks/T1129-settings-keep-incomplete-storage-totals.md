---
id: T1129
title: Settings — Keep incomplete storage totals distinct from complete readings
status: in-progress
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T00:26Z
parent: T802
---

## Goal

D526 allows an administrator to see a total for each other account. Everyone else gets one combined amount, even when the reading is incomplete.

The current accounting model accepts only a number for that total. Check whether it can represent a partial reading without revealing account details or retaining an earlier administrator result.

Use generated answers and keep the service contract with OS T803. Keep the existing design round separate.

## Done when

- [x] Trace the account totals in storageReport and the T802 sample. Give OS T803 any gaps or questions on its reply. Keep this exercise separate from choosing an interface for OS.
- [x] Use generated whole, partial and missing readings. Check an ordinary answer directly after an administrator answer. Make sure an incomplete amount cannot be mistaken for the whole, counted twice or silently reported as zero.
- [ ] Review any nonvisual correction with Apps and verify both Linux targets before landing. Coordinate visible changes in T802 and check the live service once T803 provides it.

## Log

- 2026-12-24T00:19Z started: Tracing Other People from the T802 sample to storageReport. Comparing full, incomplete and unavailable readings on generated data only, keeping T803’s choice of service reply open.
- 2026-12-24T00:20Z The current calculation accepts a whole number and optional account rows. The T802 sample uses an independent type. Its missing-figures example sets Other People to undefined and skips the People group.
  - Comparing same-value replies after a change of role. A partial amount needs its own representation so a measured subtotal of zero cannot appear as a whole zero.
- 2026-12-24T00:22Z Prepared a one-file calculation trial under build/t1129. It keeps partialBytes separate from total, projects a combined subtotal without extra fields and reuses the existing size bounds. The generated trial includes a deliberate old-row merge for comparison with replacement.
- 2026-12-24T00:23Z The bounded guest attempt ended before execution with all three shared slots busy. Switching to the existing local Node runtime under the Apps lock. The calculation imports no service or native code. Verification on both Linux targets still belongs to a later step.
- 2026-12-24T00:24Z Strict types and the 14 existing plus four generated cases passed on both original and candidate in the local arm64 Apps slot. The original discards a partial 60 GB or partial zero. The candidate preserves the measured subtotal without exposing it as a whole. Whole zero and missing remain distinct.
  - A fresh combined answer after 42 GB and 18 GB administrator rows contains no individual detail. The account bar remains 314 GB with 152 GB available. Deliberately merging only a number over the old rows can look identical to a valid administrator answer. A future reader must replace the entire result and retire old requests on access changes.
- 2026-12-24T00:24Z checked: Use generated whole, partial and missing readings. Check an ordinary answer directly after an administrator answer. Make sure an incomplete amount cannot be mistaken for the whole, counted twice or silently reported as zero.
- 2026-12-24T00:24Z Replay with bash build/t1129/check. Two runs produced identical generated records. The isolated model.patch applies to 110667452. No tracked Settings or sample changes.
  - For Apps to confirm with OS T803, distinguish no usable measurement from zero measured over only part of the accounts. Confirm how missing readings affect the administrator view. No Kit change identified.
- 2026-12-24T00:24Z blocked: Awaiting Apps review and T803 coordination. Both Linux targets, live measurements and the separate T802 visual review are still pending.
- 2026-12-24T00:26Z started: OS clarified the shape of an incomplete answer in T803. Extend the model trial to include administrator readings for each account.
- 2026-12-24T00:26Z An omitted amount has a reason. A partial amount is a lower bound that can be zero. Only a complete zero means nothing was used.
  - An administrator still gets the readable rows when a measurement fails. A failed list means no rows and no sum. An ordinary account always gets one combined answer without account details. Replace the entire previous answer each time.
- 2026-12-24T00:26Z checked: Trace the account totals in storageReport and the T802 sample. Give OS T803 any gaps or questions on its reply. Keep this exercise separate from choosing an interface for OS.
- 2026-12-24T00:26Z unblocked: Extending the isolated comparison with OS’s T803 clarification. Keeping the first trial intact. An unavailable account reading retains its reason in the administrator detail and cannot add a known zero to the sum.
