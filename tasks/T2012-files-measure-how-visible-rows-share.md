---
id: T2012
title: Files — Measure how visible rows share bounded detail reads while scrolling
status: done
owner: Files cache reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:54Z
parent: T1999
---

## Goal

Use the T1999 trial and generated folders to see how long a visible detail waits when another window scrolls past rows with slow metadata. Count occupied reads and stale deliveries. Avoid new windows or changes to the List preview.

## Done when

- [x] Compare one moving reader and a second steady reader with three occupied slots. Release one slot while scrolling continues and measure completed work before the visible detail arrives. Check that closing both releases the resources.
- [x] Review the replay and identify the next step for T1133, including what happens if every slot stays blocked.

## Log

- 2026-12-27T08:47Z started: Checking how a steady visible reader shares the T1999 detail limit with a second reader that moves past rows. Generated folders and held replies only.
- 2026-12-27T08:48Z Reading the trial at 92d5a28db. Detail slots admit folders, each with up to 24 sequential child lookups. The cache checks the pinned directory again before delivering a batch. I will separate counts at the start of the steady lookup from counts at its callback.
- 2026-12-27T08:50Z With three held replies, no fresh lookup started. Releasing only the middle one let a steady row in another folder follow 24 moving child reads when that batch stayed visible, one when it retired mid-read and zero when the steady folder queued first.
  - In a shared folder the steady lookup began after 24 moving reads but its update followed 32. Both readers closing removed waiting turns. Held pins lasted until their delayed replies finished. All six cases drained to zero without late or duplicate deliveries.
- 2026-12-27T08:51Z Two one-folder controls matched on main and the trial. When eight readers joined the exact row during eight lookups, the ninth lookup returned the revised size. That freshness check is required.
  - There is a separate pre-start case. A moving reader revisited the steady row while each preceding lookup was held. The steady row was selected for a batch but never started until the joins stopped, behind nine other lookups. Testing a private change that consumes requests still pending before the lookup starts.
- 2026-12-27T08:52Z I repeated the six scrolling cases on the trial reader. With three occupied slots nothing fresh started. After one release the steady reader in a different folder waited for 24, one or zero other lookups depending on order and cancellation. The same-folder example delivered after 32. All the held handles closed after the replies drained.
  - The private change matches the reviewed diff. I repeated six more cases on each of main, T1999 and that change. All 18 results matched the saved comparison. The visible row started behind one lookup instead of nine when a new reader arrived before its turn. Joins after a lookup started still requested a fresh answer.
- 2026-12-27T08:53Z An isolated correction allows a queued reader to use the lookup that is just about to start. The pre-start case went from nine preceding lookups to one. The smaller three-row regression failed on the original and passed with the change. Both existing focused checks passed on each version.
  - The private correction preserved the ninth-read result on eight mid-read joins, the live reader after an edit, invalidation and listing replacement. All six held-slot scenarios repeated unchanged, with zero late or duplicate deliveries. No existing checkout or preview changed.
- 2026-12-27T08:53Z checked: Compare one moving reader and a second steady reader with three occupied slots. Release one slot while scrolling continues and measure completed work before the visible detail arrives. Check that closing both releases the resources.
- 2026-12-27T08:53Z Private handoff in build/t2012 with replay, compare, regression, review.patch and test.patch. Counts cover generated Mac rows with held responses and controlled watcher notifications. T1133 still needs real List subscriptions and latency checks on Linux. All three stalled slots still prevent any new detail from starting.
- 2026-12-27T08:54Z I ran the new regression on the T1999 reader. The later row finished ahead of the steady row. With the private change, the steady row kept its turn. All three focused tests passed and the six scrolling cases gave identical results to the original trial.
  - Keep the two patches together in build/t2012. Check the Linux reader and the installed List when the design permits it.
- 2026-12-27T08:54Z checked: Review the replay and identify the next step for T1133, including what happens if every slot stays blocked.
- 2026-12-27T08:54Z done

## Result

Repeated requests could postpone a visible row before its lookup began. The private change preserved its turn and discarded stale replies. If all three slots stall, new reads still wait. The List preview and product code are unchanged.
