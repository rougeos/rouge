---
id: T1378
title: Settings — Review the account storage reply with OS before implementation
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T10:05Z
parent: T802
---

## Goal

OS is designing the first local answer for Settings in T803. Review it against D526 and the existing account, administrator and storage examples. Separate what the active account can still use from the space physically occupied on disk.

Review the proposed reading with OS before it becomes a service. File browsing, cleanup and the appearance of the pane stay separate.

## Done when

- [x] Check the proposed account and disk quantities against generated examples. Identify absent and overlapping amounts and any values the current controller cannot represent without losing information.
- [x] Check the ordinary and administrator answers, including missing values, equal totals and loss of privileges. Give OS the result and name remaining work for Settings without claiming a live measurement.

## Log

- 2026-12-24T09:59Z started
- 2026-12-24T10:00Z Confirmed the current Settings accounting and its tests still match the T1270 baseline. Replayed all 47 comparisons, including 155 changes at identical totals. The revised T1129 calculation distinguishes unavailable, partial zero and whole zero. The current calculation cannot.
  - Settings now treats available as current free plus any known growth, and used as capacity less free. Check what those numbers mean in the proposal, including reserve and any space already set aside for a signed-in person.
- 2026-12-24T10:00Z blocked: OS confirmed that Apps will receive the T803 draft for review before implementation. The generated examples are ready.
- 2026-12-24T10:01Z unblocked
- 2026-12-24T10:01Z OS supplied the first proposal. Checking the proposed account and disk totals against the existing examples, including account and role changes.
- 2026-12-24T10:05Z The five amounts in the sample add up to 511,101,108,224 bytes. The current Settings calculation can overstate writable space by including the minimum another signed-in person keeps. With no spare space outside the accounts, that can be the full 256 MiB shown as shared.
  - OS accepted keeping free separate from the shared upper bound. It also accepted an independent key for each unnamed folder and distinct empty, partial zero and unavailable results. Clear details at a role change, loss of the file or expiry, even when totals are unchanged.
- 2026-12-24T10:05Z checked: Check the proposed account and disk quantities against generated examples. Identify absent and overlapping amounts and any values the current controller cannot represent without losing information.
- 2026-12-24T10:05Z checked: Check the ordinary and administrator answers, including missing values, equal totals and loss of privileges. Give OS the result and name remaining work for Settings without claiming a live measurement.
- 2026-12-24T10:05Z done

## Result

Reviewed the first T803 proposal and replayed all 47 Settings comparisons. OS accepted the changes. App sizes will have their own measurement time.

Kit T1379 owns the reader. T1380 checks the revised fields before the service lands. These are generated examples.
