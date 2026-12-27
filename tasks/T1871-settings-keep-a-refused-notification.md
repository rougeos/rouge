---
id: T1871
title: Settings — Keep a refused notification change distinct from a lost reply
status: done
owner: Settings answers agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:40Z
parent: T1743
---

## Goal

Kit T1859 changes the result when the notification service refuses a request before it reads it. Check the private T1743 Settings controller with the reviewed Kit client at c978fc325 and its parent. An early refusal, a request that was never sent and a lost answer after a save have different consequences.

Use the existing isolated fixtures and generated answers. Keep the comparison private. No live accounts, design changes or service changes.

## Done when

- [x] Show which results the public Kit reader exposes to the controller in each case. Follow a stale displayed revision and an overlapping read. Check that the controller never shows an unconfirmed change or sends the same write twice.
- [x] Compare with the earlier behavior and preserve the successful path. Record a short replay, any remaining gap and the difference from the installed check in T1859.

## Log

- 2026-12-27T00:31Z started
- 2026-12-27T00:32Z Both earlier private Settings fixtures have the same controller. Only Kit serviceCall.ts changed in the public reader path. I am holding read and save events separately so the revised decoder and the prior one receive the same simulated failed write, complete refusal or empty reply.
- 2026-12-27T00:32Z Pressure reached level 2 while preparing the comparison. The replay will wait for normal pressure and the shared lock. Its in-memory transport supplies both failed-write events and any unread reply bytes. No live socket or native module is used.
- 2026-12-27T00:33Z The first 25 generated cases per revision completed under normal pressure. With Kit c978fc325 the public Save changed from notKnown to refused/notAllowed on early refusal and refused/notSent on a failed write with no complete answer. Both lead to one fresh read and no retry. An accepted call with a lost reply still gives notKnown.
  - A focus while saving preserves the refusal. A focus while the recovery read is still pending discards it. Both reads returned no at revision 41, but the final snapshot omitted the refusal. Full reproduces that case on both revisions.
- 2026-12-27T00:34Z At each pin 29 cases recorded 59 Reads and 26 Save calls. One case had a second deliberate press after revision 43. Duplicate and stale callbacks sent nothing. The displayed choice always had a confirmed answer. Overlapping refreshes kept revision 42 out of the stale case.
  - Reusing the same private controller after all its readers leave can carry an old refusal into a new visit. A separate comparison kept the reason across overlapping reads only in the same visit. It cleared the reason for a new visit without extra calls.
- 2026-12-27T00:34Z checked: Show which results the public Kit reader exposes to the controller in each case. Follow a stale displayed revision and an overlapping read. Check that the controller never shows an unconfirmed change or sends the same write twice.
- 2026-12-27T00:35Z Repeated the bounded comparison. Both logs match apart from lock wait. A kept Save uses its returned choice immediately unless a new activation needs another read. A failed follow-up read leaves the state unavailable.
  - The replay exercises the real public Kit decoder and the T1743 caller over generated transport events. Linux socket behavior and the installed T1744 rerun remain with T1859. The Settings layout and receiver check remain with T1743.
- 2026-12-27T00:35Z checked: Compare with the earlier behavior and preserve the successful path. Record a short replay, any remaining gap and the difference from the installed check in T1859.
- 2026-12-27T00:40Z I confirmed all 29 scenarios per pass against the original and proposed Kit readers and repeated the comparison with the combined source at 278296ed9. Each pass made 59 reads and 26 saves. The old task fixture and its private comparison differed in the displayed refusal with no extra calls.
- 2026-12-27T00:40Z done

## Result

Kit distinguishes a refusal before writing, an unsent request and a lost answer after sending. No automatic repeat write occurred. Refocusing during the reread could discard the refusal, and reusing the controller could carry it into the next visit.
The private comparison assumes a visit ends when the last listener leaves. The installed reader and the Settings design still need separate checks.
