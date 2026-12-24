---
id: T1310
title: Store — Check cancellation during a long search for a runtime
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:35Z
parent: T851
---

## Goal

OS measured an installation that stayed in Preparing for a minute and another that failed after five minutes while looking up a runtime on a different source. Exercise these waits with generated replies and a controlled clock against the reviewed Store and Kit code.

Check whether someone who changes pages can still cancel while the job allows it, what happens when the service advances at the same time, and which source the Store can truthfully describe after a failure. Keep this comparison in the build folder. Do not connect to a real source or change the design.

## Done when

- [x] Count requests during the long wait, on cancellation, on late completion and after a failed lookup. Verify what a second page sees and whether a retry needs fresh information.
- [x] Distinguish a lost connection from a reported source failure. Record any incorrect action or attribution with the smallest reproduction, and identify what still needs an installed trial.

## Log

- 2026-12-24T07:27Z started
- 2026-12-24T07:28Z The T516 branch sends full Watch readings at least every ten seconds. Kit waits 30 seconds between readings. A Store request can still be preparing after many identical answers. The selected app and commit control Cancel, and the job has an app source but no field for the runtime lookup’s source. Checking the actual Kit timeout and controller lifecycle with a controlled clock.
- 2026-12-24T07:30Z With real Kit calls on generated in-memory answers, Preparing lasted 60 seconds on one Watch, List, Look and Install. Five identical ten-second answers added no controller or reader commits. Matching the page again enabled Cancel before Look returned. Two readers shared a single Cancel. Watch later reported cancelled.
  - After 30 seconds of silence the reading became unknown. A new Watch one second later restored the same job. A reported SourceDown after 29 heartbeats led to a local List only. A deliberate retry queried Watch once more when the new Install answer preceded its job row. Checking both reply orders and intervening pages.
- 2026-12-24T07:32Z All nine scenarios matched across two controlled runs. An explicit retry after failure required a new List, Look and activation. The extra one-shot Watch happened when the accepted retry preceded its new live row. Watch retired that read when the row arrived. A delayed TooLate reply and an uncertain Cancel left the actual result to Watch.
  - An unrelated page kept its own offer. For the same app at a different source, the action controller still exposes the previous job with its original source. The source-specific jobs list excludes it and Cancel is unavailable. Only the original page could cancel this acknowledged job.
- 2026-12-24T07:32Z checked: Count requests during the long wait, on cancellation, on late completion and after a failed lookup. Verify what a second page sees and whether a retry needs fresh information.
- 2026-12-24T07:34Z Replay and pinned source hashes are in build/t1310. Across nine generated scenarios 115 identical Watch replies caused no extra requests or React commits. No controller correction is indicated.
  - A silent Watch leaves status unknown. Offline is explicit. SourceDown gives no evidence of which source failed. The Install source in the job identifies the app origin even when another source supplies the runtime.
  - An installed trial still needs to check the actual resolver and delays, cancellation at the commit boundary, separate processes and presentation.
- 2026-12-24T07:34Z checked: Distinguish a lost connection from a reported source failure. Record any incorrect action or attribution with the smallest reproduction, and identify what still needs an installed trial.
- 2026-12-24T07:34Z blocked: Awaiting Apps coordinator review of the nine controlled Store scenarios and attribution guidance in build/t1310.
- 2026-12-24T07:35Z I checked the manifest and repeated all nine cases. Their outputs matched, including 115 repeated readings without additional service requests or React commits. The simulation exercises controller updates rather than drawing or real network delays.
- 2026-12-24T07:35Z done

## Result

One cancellation reached the original waiting job across two readers. A confirmed outcome survived a late Cancel answer. A failed source lookup and a silent connection stayed distinct. Real installation and visual checks remain with T851 and T508.
