---
id: T1384
title: Settings — Keep the disk and account readings separate in the storage calculation
status: in-progress
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:19Z
parent: T1129
---

## Goal

Build the nonvisual projection of the T803 reading supplied by Kit T1379. Free can be used immediately. Shared is a possible addition only. Do not count it in the current account or as guaranteed free. Keep the three measurement states, including partial zero.

Preserve a usable independent measurement when another is missing. Accept the administrator’s partial list and keep each unowned folder distinct. Replacing or losing the reading clears administrator detail. The later file and program measurements are independent and cannot fill a gap in the disk total.

## Done when

- [x] Cover the T1380 examples, incomplete and inconsistent sums, overflows, unavailable list, unnamed rows and an ordinary or missing reading after an administrator’s at the same totals. Preserve existing app and file examples and show no stale rows.
- [ ] Review the change with Kit’s published types. Verify both Linux targets and compare with main before landing the nonvisual calculation. The subscription, installed check and design remain separate.

## Log

- 2026-12-24T10:14Z started
- 2026-12-24T10:16Z Kit now publishes the report types on b30bb78a3. Using that typed dependency in scratch against Settings at 1bd7fb761.
  - The existing example combines free and growth. The new disk calculation will keep free, shared and unmeasured separate and will not count the detail rows again.
- 2026-12-24T10:18Z The new calculation passed strict Settings types against Kit T1379 and the first 23 local checks, including all 14 existing storage checks.
  - An incomplete disk with no remaining bytes still reports incomplete. A missing capacity leaves an independent free reading available. The calculation keeps administrator rows only when their amount and coverage match the reported subtotal.
- 2026-12-24T10:19Z checked: Cover the T1380 examples, incomplete and inconsistent sums, overflows, unavailable list, unnamed rows and an ordinary or missing reading after an administrator’s at the same totals. Preserve existing app and file examples and show no stale rows.
