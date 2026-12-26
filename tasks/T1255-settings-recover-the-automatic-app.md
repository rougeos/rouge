---
id: T1255
title: Settings — Recover the automatic app updates switch from a fresh Watch
status: done
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:40Z
parent: T852
---

## Goal

T516 has a concrete service interface for the automatic updates switch. The early Settings trial in T852 used an extra read that the accepted interface does not need. Check that the switch recovers from a delayed or lost write with a new Watch alone.

Keep the Settings design and real service unchanged. Use generated service replies, the public controller and two Settings consumers.

## Done when

- [x] Compare the old trial with the T516 contract. Cover the first snapshot, repeated identical values, a delayed old reply, an unreadable saved value, a lost write, a refused write and a concurrent change from another window.
- [x] Keep one subscription per process while needed. Verify the final unsubscribe, re-opening and manual retry after a disconnect. A lost reply must not cause a second write. Report what still needs Kit T1254.

## Log

- 2026-12-24T05:37Z started
- 2026-12-24T05:38Z The old T852 trial makes a one-shot Settings call on open, Check Again and a lost write. The T516 interface at 9b99af1b5 says the first snapshot on a fresh Watch is current. I will remove the separate read in a private copy and compare subscription counts and stale replies with two mounted consumers.
  - Kit exposes followService and the result types. The Apps Watch and SetUpdates descriptors are pending in T1254. This trial will supply generated outcomes and no protocol reader.
- 2026-12-24T05:39Z All 12 earlier cases passed first on both trials. A second run with a paired scenario counted calls across opening, a lost write, disconnection and Check Again. The old trial made three Settings reads, three Watches and one write. The new trial needed three Watches and the same single write.
  - The first fresh snapshot supplied the current state even if it differed from the press. Another change could still follow. Explicit Off, unreadable, unavailable and refused saves stayed distinct.
- 2026-12-24T05:39Z checked: Compare the old trial with the T516 contract. Cover the first snapshot, repeated identical values, a delayed old reply, an unreadable saved value, a lost write, a refused write and a concurrent change from another window.
- 2026-12-24T05:39Z Two repeats passed strict types and all 13 baseline and 15 Watch-only checks. Two mounted consumers shared the source. Thirty-two job-only snapshots with identical switch readings caused no extra renders. The final close released the source. Reopening waited for a new first value. A terminal failure stayed unavailable until a manual check.
  - Replay with bash build/t1255/replay. Kit T1254 still needs the typed Watch and SetUpdates methods, ordered fresh snapshots, cancellation and terminal results. SetUpdates allows 30 seconds in the service contract. Kit’s generic single call otherwise defaults to 10 seconds. All replies were generated.
- 2026-12-24T05:39Z checked: Keep one subscription per process while needed. Verify the final unsubscribe, re-opening and manual retry after a disconnect. A lost reply must not cause a second write. Report what still needs Kit T1254.
- 2026-12-24T05:40Z Reviewed the replacement of the separate read and replayed the original 13 and revised 15 cases with strict types. All passed. OS confirmed that the saved setting is in the write reply and that the client must allow 30 seconds. Relayed both findings to Kit.
- 2026-12-24T05:40Z done

## Result

In the generated Settings trial two open views recovered with three Watch subscriptions in sequence and one write. The old version also needed three separate reads.
Actual service integration and the design remain with T852 and T372.
