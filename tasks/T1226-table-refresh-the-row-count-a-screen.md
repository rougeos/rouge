---
id: T1226
title: Table — Refresh the row count a screen reader reports after changing folders
status: done
owner: t1213-reader-words
area: kit
created: 2026-12-24
updated: 2026-12-24T07:44Z
parent: T1224
---

## Goal

Files has three rows in Home and one in Study. Open Study, then select Marker.txt. Orca announces Study and Marker.txt but reports three rows. The public Table already answers one. One Back restores Study selected in Home.

See Apps T1224 and hosted arm64 gh-51510205509 on 02425fd8d. The earlier header correction is present. Check how a reader learns about children changing in an existing table. The reason for the old count is still unknown.

## Done when

- [x] Reproduce the difference between Orca and public table state, check both shrinking and growing in place, and locate the cause. Distinguish a missing notification from a reader issue.
- [x] Check the corrected behavior with a real reader using text output only. Keep the correct static row count and first folder activation. Coordinate the Files replay with Apps.

## Log

- 2026-12-24T04:41Z assigned: t1213-reader-words
- 2026-12-24T04:42Z started
- 2026-12-24T04:48Z Reproduced on a small table (gh-51511727132, 02425fd8d): NRows 3, 1, 3, 1, 5 and Orca says 3 rows each time. Orca keeps a table's row count and drops it when a change comes from a table object; our changes come from the boxes between the table and its rows (panels), which are not one. Apps' Files run agrees (gh-51511646459). Looking for the smallest signal that makes it ask again.
- 2026-12-24T05:03Z Role none on the boxes between a table and its rows did not work (gh-51512599863): the signals still came from a panel, Orca still said 3, and table checks and the stored tables tree broke. Reverted. Now: a renderer patch, the table sends attributes-changed when its row count changes (29 lines), with assistive.table.count. Verifying in gh-51514313149.
- 2026-12-24T05:23Z gh-51514313149: the attributes signal works (Orca asks again), but NRows itself stays old after an in-place change (3 to 5, 3 to 1) until the first row is redrawn.
  - A second cause, from the source and not yet proven: the renderer's a11y walk cache re-reads only the direct child of a virtual list. Probing in gh-51517284433. Told kit-coordinator (#9472).
  - My check had a name clash that skipped assistive.rows.table; fixed in 4d84fb9f6.
- 2026-12-24T05:24Z The coordinator's answer: the second repair goes in too if its job proves it, as a patch of its own, with its cost measured for a table of 12,000 rows and a check of the count when rows come and go in the same folder. The next renderer pin waits for it.
- 2026-12-24T05:26Z kit-coordinator said yes to the second repair (#9473), with its cost measured and a check of place.
  - Both patches and the checks are at d2cf24f35. The full job starts once the probe gh-51517284433 is read.
- 2026-12-24T05:49Z Probe gh-51517284433 proved the second cause: with the flag carried into the row, 85 passed 0 failed; without it assistive.table.count fails.
  - Full job gh-51520978507 started at d2cf24f35: each patch left out in turn, the places check, the cost with a reader on, and the Orca hearing.
- 2026-12-24T06:18Z checked: Reproduce the difference between Orca and public table state, check both shrinking and growing in place, and locate the cause. Distinguish a missing notification from a reader issue.
- 2026-12-24T06:18Z gh-51520978507 at d2cf24f35: with both patches 86 passed 0 failed; with neither or either left out assistive.table.count fails.
  - Orca says the new count after in-place growing, shrinking and rows put in above. Two changes 30 ms apart: once it kept the first count (Orca drops a repeated signal within 0.1 s); no timer.
  - Cost of the second patch, median per pass: commit 155 to 528 us, scroll step 367 to 681 us; no passes without a reader.
  - Open: the Files replay with Apps (told), and the renderer pin.
- 2026-12-24T06:20Z Accepted at d2cf24f35. Both patches are in the renderer's next pin (be2f9afa), and the checks are in the next batch.
  - Each patch was left out in turn and the count check failed each time. With a reader on, a commit costs 0.53 ms instead of 0.16 in a table of 12,000 rows; with none, nothing.
  - Taken as it is: two other counts within a tenth of a second. Orca drops a signal that repeats that fast and can say the first count until the next change. No timer is added for it.
- 2026-12-24T06:35Z Apps' Files replay (T1278, gh-51526638784) still hears 3 rows for 5 when focus arrives with the rows. From the source: my signal goes out after the focus signal. Changed the attributes patch to send it first, with assistive.table.count.focus, at 1db42e37d; gh-51527869875 shows it before and after. Told apps-coordinator and kit-coordinator (#9552).
- 2026-12-24T06:45Z Apps gh-51528077704 at 1db42e37d: with the signal sent first, Files still hears 3 on entry when focus comes with the rows. Order alone does not fix it. Checking Orca's event priority (gh-51529485881); my own run gh-51528417291 is still going.
- 2026-12-24T06:56Z Orca still says the old count where focus enters the table together with new rows: it processes focus before attributes-changed whatever the order (gh-51528417291, gh-51529485881).
  - Reverted 1db42e37d; head 37eb9ea8f has the same tree as d2cf24f35, which fixes NRows, row places and the other cases.
  - Waiting for kit-coordinator: take the two patches and record the limit, or look for a larger change.
- 2026-12-24T06:59Z Accepted at 37eb9ea8f, the same tree as in the next pin. The count and the places are right in what any reader can ask for.
  - Left open and written down: when the focus enters a table in the same moment as its rows change, Orca 50.3 says the size it had read before. It takes the focus first, whatever order the signals come in, and it keeps the size of its own accord.
  - A new identity for the table at each change would cure it and could lose the focus and the scroll position: not done.
  - Telling Orca's project is the owner's call.
- 2026-12-24T07:00Z kit-coordinator accepted 37eb9ea8f with the two patches (#9611): the table keeps its identity, no timer. The focus case stays a known Orca limit, which the coordinator writes down. Nothing left with t1213-reader-words; its listeners are ended.
- 2026-12-24T07:44Z checked: Check the corrected behavior with a real reader using text output only. Keep the correct static row count and first folder activation. Coordinate the Files replay with Apps.
- 2026-12-24T07:44Z done

## Result

On main in 1106105a0; kit run 51534947132 and desktop run 51534951840, read job by job. One limit of the reader itself is written down in 48efe73e1.
