---
id: T1251
title: Notes — Check a Quit that arrives during a blocked save
status: done
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:33Z
parent: T978
---

## Goal

Kit can return false when an app is already quitting. T978 registers an unsaved draft after SQLite rejects a write. Determine whether a Quit arriving while the write is blocked can leave a rejected edit unprotected.

Compare the current approach with a short registration before the write, using generated notes only. Leave the preview and recovery policy untouched.

## Done when

- [x] Trace when Kit can accept a Quit relative to a synchronous edit, including a delayed write, an already accepted Quit, and an ordinary successful save. Distinguish a false reply from an exception.
- [x] If a gap exists, compare a bounded remedy with the current controller. Measure the extra requests and effect on typing, verify retained edits and successful retries, and state what depends on native routing. No preview changes.

## Log

- 2026-12-24T05:29Z started
- 2026-12-24T05:30Z The default Kit model runs JS on a worker. Native Quit and last Close can take the work mutex on the drawing thread while that worker is in SQLite. A key routed through JS cannot itself run until the worker returns. T1055 proved that later work is refused on both Linux targets.
  - The T978 tracker ignores false and records the count as announced. An exception instead leaves the count eligible for another report. I will time a controlled cross-thread request during an actual locked write and compare a pre-write announcement. The real database wait setting will be recorded separately.
- 2026-12-24T05:32Z The stock Notes connection had busy_timeout 0. With another writer it returned SQLITE_BUSY in under 0.02 ms on the pilot. A 75 ms private timeout created a real delay for a controlled concurrent Quit.
  - The second thread observed no work about 14 ms into a 97 ms blocked call. The late report returned false. A registration just before UPDATE deferred the same request and one Retry saved the edit. Native ordering is modeled. SQLite lock and public JS dispatch are real.
- 2026-12-24T05:32Z checked: Trace when Kit can accept a Quit relative to a synchronous edit, including a delayed write, an already accepted Quit, and an ordinary successful save. Distinguish a false reply from an exception.
- 2026-12-24T05:33Z Both 14-case runs matched in outcome. A successful delayed write cleared the guard and the queued Quit proceeded once without a question. If Quit had already won, false prevented a guarded update. A thrown registration kept the edit available and a second report worked. Each of two latest drafts saved once on Retry. Stale callbacks did nothing.
  - Four paired 150-edit blocks per run gave 1,200 extra work requests per 600 successful edits. Across both runs the median handler times per block were 18–22 µs initially and 23–32 µs guarded. These omit native overhead. Linux can start a new login-service worker on each idle-to-active transition.
  - Replay with bash build/t1251/replay. The concurrent Quit decision is modeled. Before adopting this private trial, measure actual native typing costs and retain T977 for process loss.
- 2026-12-24T05:33Z checked: If a gap exists, compare a bounded remedy with the current controller. Measure the extra requests and effect on typing, verify retained edits and successful retries, and state what depends on native routing. No preview changes.
- 2026-12-24T05:33Z The coordinator replay matched all 14 scenarios and eight request counts. At the ordinary timeout a busy writer returned in 12 µs. With a test timeout a concurrent request was accepted 10 ms into the 100 ms failed write. The prior saved version survived on disk.
  - The pre-write trial deferred that request and the latest draft saved once on Retry. Native requests and login service work were absent.
- 2026-12-24T05:33Z done

## Result

Native Quit can win while the JavaScript worker is saving. Once accepted, a later work report cannot prevent exit. A shortcut that first needs the worker has different ordering.

Pre-registering the edit protected the delayed write at the cost of two host calls per successful edit. Three controlled runs used real SQLite and a modeled native decision. The default writer did not have the 75 ms test timeout. No change to Notes or recovery policy.
