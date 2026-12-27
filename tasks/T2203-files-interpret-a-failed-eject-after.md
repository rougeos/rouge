---
id: T2203
title: Files — Interpret a failed eject after sleep and a lost disk service reply
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T21:34Z
parent: T2031
---

## Goal

OS T2034 adds an optional after_sleep field for a failed eject. A disk that disappeared while the computer slept has a separate during_sleep field. Compare those cases with T2192 using the proposed interface and example records.

Use generated events and two simulated windows. Check what Files can know when Eject loses its reply, including a service restart and an older result still in the list. Leave wording and mounting policy open.

## Done when

- [x] Show why only a current matching done allows a removal notice. Compare closing, a missing result, a failed eject repeated before reopening, reopening then ejecting, delayed replies and a same-name replacement.
- [x] Distinguish an unavailable service reporting busy, volumes held busy and a closing refusal. Document what is safe to suggest, what is unknown and which cases still need Kit or disposable hardware. Leave a repeatable comparison without any real disk access.

## Log

- 2026-12-27T21:28Z started
- 2026-12-27T21:28Z Comparing the proposed public disk records with T2192. I will separate what two windows know about a current attachment from what they can prove about an unanswered request.
- 2026-12-27T21:29Z Captured the three proposed public inputs at 21:28 UTC. They differ from the worktree commit 2442aaf3b. Against 6e327373a the 58 examples add one failed eject with after_sleep. The NotEjected reply remains identical to the general failure.
  - The request carries only the attachment. An unchanged success on the same reader cannot identify a later unanswered call. I am checking that case with a queued notice from the first eject.
- 2026-12-27T21:31Z Found a missing guard in T2192. A queued done for a powered reader still passed its display check after a second unanswered eject left that record in place. Retiring the older notice at the next local request reduced that case from one display to zero.
  - A repeated failure need not carry after_sleep. The trial now uses the current failure record for this detail. Reopening the volume still needs its own new confirmed eject.
- 2026-12-27T21:31Z The capacity error leaves both simulated visits in place. A busy eject closed one volume and kept the other open. A refusal for closing does not tell us that this particular disk is closing.
  - A watch that skipped closing let an earlier folder read through on the busy survivor. I will compare retiring that visit when the busy outcome first appears.
- 2026-12-27T21:31Z checked: Show why only a current matching done allows a removal notice. Compare closing, a missing result, a failed eject repeated before reopening, reopening then ejecting, delayed replies and a same-name replacement.
- 2026-12-27T21:32Z I replayed the first 39 cases. The old queued notice appeared once and the trial suppressed it. Kit has added the case to T2035.
  - When the watcher missed closing, a late listing could also survive a busy eject. Check that one new busy event retires that visit without repeatedly invalidating the next one.
- 2026-12-27T21:32Z Cases 39 and 40 compare the same missed closing. Retiring idle reads on the first new busy result rejected all four old callbacks in two windows. The two old holds released once each. A fresh read on the surviving opening completed after duplicate, older and later reports.
  - All 40 generated comparisons passed. The trial takes a fresh pre-request written value as a conservative bound and does not issue a request during known closing. A new eject number identifies an event, not its caller.
- 2026-12-27T21:33Z Left a repeatable private comparison with the public input identities and the distinction between disk status and attribution to a call. OS proposes using the preceding eject number for the disk as the lower bound. Confirm fresh numbers for failed and busy attempts on the service. Kit, live writes and disposable hardware remain unverified.
- 2026-12-27T21:33Z checked: Distinguish an unavailable service reporting busy, volumes held busy and a closing refusal. Document what is safe to suggest, what is unknown and which cases still need Kit or disposable hardware. Leave a repeatable comparison without any real disk access.
- 2026-12-27T21:33Z I replayed all 40 generated cases. The output matched the captured run exactly. The final case retired two idle holds once each, rejected four delayed replies and kept the new visit through four reports.
  - OS is checking eject numbering on failed and busy attempts. Kit has both examples for T2035. T2206 follows an active copy through this transition.
- 2026-12-27T21:33Z done
- 2026-12-27T21:34Z OS added the retained done example and the higher-number check in the T2034 branch at ca840da7e. I read the service test for done, busy, failed and restart. Calls joining the same in-progress eject share its number.
  - Replayed 40 cases with all 59 current examples and added three checks. Both windows suppressed an old success for the open volume in state-ejected-before and for generated opening and closing variants. No device was used.

## Result

The comparison blocked a stale removal notice and a late folder reading. A failure marked after_sleep leaves writes unconfirmed. Without evidence matching this request, an earlier success cannot confirm it.
Only generated states were used. Service numbering, current roots, active copies and physical media still need checks.
