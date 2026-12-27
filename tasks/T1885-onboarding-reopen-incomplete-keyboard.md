---
id: T1885
title: Onboarding — Reopen incomplete keyboard changes from the progress database
status: done
owner: Setup persistence agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:21Z
parent: T497
---

## Goal

T1883 passed the unfinished change directly to a second process. Replace that handoff with the progress database used in the T1845 and T1849 trials. Move Home between processes and check the shared computer helper against the last committed review.

Use only generated settings. Do not create an account. A lost reply must never cause another save on startup.

## Done when

- [x] Interrupt before and after a progress commit. Distinguish the active keyboard, its saved value, the reviewed choice and the current draft. Count received requests on restart and after deliberate acceptance.
- [x] Report a bounded replay, storage used and the limits of the result. Preserve unrelated choices and require another review if an earlier write appears late.

## Log

- 2026-12-27T01:10Z started
- 2026-12-27T01:10Z T1845 staged JSON, while T1849 used a single SQLite row with Kit LiveDb. I will reuse the latter with the T1845 generated shape and unchanged T1883 caller. Only the fake will supply active and saved computer values. Memory pressure is 2 during preparation.
- 2026-12-27T01:11Z At normal pressure all six interruptions recovered the last committed review and draft in fresh Home directories. Before commit the prior draft survived, after commit the new draft did. Each writer made one request. Twelve later processes made none. The four pending or unknown cases required fresh review on a simulated late change. Definite refusal left the live layout unchanged.
- 2026-12-27T01:12Z checked: Interrupt before and after a progress commit. Distinguish the active keyboard, its saved value, the reviewed choice and the current draft. Count received requests on restart and after deliberate acceptance.
- 2026-12-27T01:12Z Two passes of bash build/t1885/replay produced identical traces apart from the lock wait. SQLite and WAL peaked at 28,848 logical and 32,768 allocated bytes. Clean close left 8,192. Language, zone, offline and explicit accessibility choices survived.
  - Progress retains no prior reply status. A saved match may still differ from the active keyboard. The fake injects the late value. Process exit on the Mac does not establish power-loss durability, actual service ordering, keymap behavior or OS quota enforcement.
- 2026-12-27T01:12Z checked: Report a bounded replay, storage used and the limits of the result. Preserve unrelated choices and require another review if an earlier write appears late.
- 2026-12-27T01:21Z Repeated the eighteen generated process runs with the same setup caller. All comparisons matched, apart from the time spent taking the local lock. Six presses reached the helper. The twelve restarts made no writes.
- 2026-12-27T01:21Z done

## Result

The new process recovered the last committed review and draft from SQLite with Home changed. It required a fresh review after a late change. A draft alone cannot establish the last service result. Installed durability and typing are still untested.
