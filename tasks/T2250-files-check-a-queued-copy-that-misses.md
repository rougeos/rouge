---
id: T2250
title: Files — Check a queued copy that misses its turn during a lock
status: done
owner: apps-transfer-claim
area: apps
created: 2026-12-27
updated: 2026-12-28T00:02Z
parent: T856
---

## Goal

In T2247 a third transfer stayed pending when another writer prevented the queue from claiming it. Find out if a live window can recover it by itself, and how to distinguish an unstarted request from a transfer whose result is uncertain.

Use only a disposable database and recording producers. Keep this separate from saving the answer of a transfer that already ran.

## Done when

- [x] Reproduce the missed claim with both slots in use. Read the two windows before and after release and after reopening. Check if ordinary queue activity, Finish or Stop releases the request.
- [x] If it stalls, try a bounded correction privately. Prove the producer can run only after a matching live claim and never after a stale, canceled or restored request. State what requires a product choice.

## Log

- 2026-12-27T23:51Z started
- 2026-12-27T23:52Z The current scheduler deletes the live job when a claim fails. A pending database row then has no live action in either reader. D529 permits starting only after a fresh matching claim in the original session. I will keep the live binding for one brief wait only if SQLite prevented the claim update from starting. No checks while memory pressure is elevated.
- 2026-12-27T23:54Z At normal pressure the focused two-reader regression failed as expected on 97f61d6bf. Two recorded copies occupied both slots, then settled under the writer lock. The queued third request lost its live action after one claim attempt and two producer starts in total.
- 2026-12-27T23:54Z The focused regression now passes with a private 100 ms delay shared by the current waiters. The retry goes through the normal scheduler and fresh host permission. Twenty-two earlier checks also pass. Next I will compare explicit Quit choices, a persistent lock, stale claims and ordering across a burst.
- 2026-12-27T23:55Z I repeated the two-reader failure at 97f61d6bf with the pressure guard. Both prior copies had a producer but the third disappeared from the live list on the first busy claim. No new work may start from a saved row alone.
- 2026-12-27T23:55Z checked: Reproduce the missed claim with both slots in use. Read the two windows before and after release and after reopening. Check if ordinary queue activity, Finish or Stop releases the request.
- 2026-12-27T23:55Z Both live readings on the baseline changed from queued to unstarted. Unlocking alone, adding another request, Finish, Stop and an earlier cancel action all left the same request pending on disk. Seven cases reopened twice each with no dispatch. A separate set of 32 waiters all missed their first claim under the lock.
- 2026-12-27T23:56Z The private trial kept FIFO order for 32 waiters and one later copy with one timer and at most two producers active. With the lock still held, the timer led to 32 refused claims in one turn. Stop, a host veto, cancellation during claim, nine changed or deleted records, and 66 candidate reopens started no stale work. I am checking the practical limit of that one-turn burst.
- 2026-12-27T23:57Z I reproduced the missed turn and checked the private trial against seven original cases, 33 candidate cases and 22 existing checks. All 66 new reopens started no work. The actual timer fired at about 102 ms.
  - The single timer still lets each waiter try a refused claim in the same turn during a longer lock. Measure that cost before considering this for the live queue.
- 2026-12-27T23:58Z The measured wake while still locked refused one claim per waiter. Median synchronous cost across three samples was 0.483 ms for 32, 1.606 ms for 128 and 3.563 ms for 256. These use a recording host and exclude the timer. A burst can grow with the queue. No claim retry occurred after the update had begun.
- 2026-12-27T23:58Z Across 38 private cases the producer started only with a matching live claim and retained selection. Seventy-six fresh sessions started nothing. A deliberately reinserted row identical in every field matched while the original owner remained live. The guard assumes one live owner. Resuming a saved record or asking what to do after repeated refusal remains a separate choice.
- 2026-12-27T23:58Z checked: If it stalls, try a bounded correction privately. Prove the producer can run only after a matching live claim and never after a stale, canceled or restored request. State what requires a product choice.
- 2026-12-27T23:58Z Private patch, replay and timing evidence ready for review. The extra nine timing cases brought the trial to 94 fresh sessions and zero replay. This was a controller check only. The visible interface, actual transfers and combined result handling remain untested.
- 2026-12-27T23:59Z Reviewed the final private trial. A single 100 ms timer reenters the normal scheduler, checks the host again and requires the original live binding and a matching pending row. It never retries an uncertain commit.
  - My 38 cases and nine timing samples reopened 94 times without starting work. After a longer lock, refusing 256 claims took 3.39 to 5.26 ms in one turn. Test this with T2249 before integrating. Keep automatic recovery after restart open.
- 2026-12-27T23:59Z Checking the private claim change with the signed T2249 result change. I will vary callback order after a brief lock and keep the writer held across both opportunities as a control.
- 2026-12-28T00:00Z Together with T2249 at 77ccc47ff the trial saved all three results with a live owner in all six callback orders. Actual timers saved 34 of 34 after release. A lock spanning all callbacks left two uncertain claims and 1 or 32 unstarted rows. Across 36 reopens nothing restarted.
- 2026-12-28T00:00Z Finish can still beat the last save. With real timers, a 17 ms separation and an immediate third completion, successful Quit canceled the second pending result write. Both readers and both reopens showed copied, uncertain, copied. Waiting for both answer callbacks before completing the third kept all three. Only the recording host and generated producers were used.
- 2026-12-28T00:01Z I replayed the private claim wait over signed 77ccc47ff. Six callback orders saved all three outcomes with a live owner. With Finish already selected, an instant third completion could cause Quit before the second delayed save. It stayed uncertain. This also happened with real timers.
  - All 18 comparisons reopened twice without replay. Do not extend the work shown during Quit or approve automatic resumption in this trial.
- 2026-12-28T00:02Z done

## Result

A busy first claim could strand every waiting copy. A private 100 ms wait kept order and required a fresh matching claim. No operation repeated on reopening. Combined with T2249, Finish could still beat a delayed result save. Keep the trial private for T856.
