---
id: T1798
title: Store — Keep a disputed listing out of Install and its result
status: done
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:29Z
parent: T1766
---

## Goal

T1793 found that two search windows can read different suppliers for the same name while Watch has no current mark. An older response could restore a listing after another window hid it.

Try the corrected search with T1768’s page checks and T1777’s completed jobs on generated data. Check an open page and a recently completed Install during the same disagreement. No service or UI changes.

## Done when

- [x] Exercise the two orders of requests and replies with both readers. Check a retained selection, an old Install action, the original job result and an unaffected source. Record whether a fresh reading resolves the disagreement without automatic retries.
- [x] Report any difference between what Search, the open page and the completed job allow, with reproducible evidence and a bounded private correction if needed. Keep the actual installation and service verification in T1766.

## Log

- 2026-12-26T21:23Z started
- 2026-12-26T21:24Z Combined 29a9b5617 with the T1765 decoder, T1789, T1766/67, T1768 and T1793. T1777 needed a one-line context adjustment at the first-Watch check, with no change to the added code. Comparing both List orders with a selected catalog page and an acknowledged completed job.
- 2026-12-26T21:26Z Six of 16 mounted comparisons failed before correction. Both reader assignments kept the current page Install enabled after Search withheld A when B started first but replied last. Retired callbacks sent nothing, but the current button sent one stale Install to the recorder. Four completed cases still described the disputed source as verified. The original Done survived.
- 2026-12-26T21:26Z I reproduced the six original failures under a fresh dependency install. The obsolete button callback sent zero requests. The newly offered action sent one request in each of two cases, after the other window had disputed the source. Four completed jobs kept a verified label in both windows.
  - These were generated replies and a recorder. There was no real installation.
- 2026-12-26T21:28Z Final control failed 12 of 18 cases, including two isolated held selections and the stricter unknown comparison in all eight disputed jobs. The private correction passed all 18, the 259 earlier cases, strict Store types and nine controller checks. A fresh B made the source changed. A later agreement on A made it verified again. Done and the original single Install survived throughout.
- 2026-12-26T21:28Z All windows must pass the same refresh owner into the page and inventory. Without that shared check, a single window only compares its own evidence. A source replacement after the final observation is still outside the Install protocol. T1766 retains the actual service and installed checks.
- 2026-12-26T21:28Z checked: Exercise the two orders of requests and replies with both readers. Check a retained selection, an old Install action, the original job result and an unaffected source. Record whether a fresh reading resolves the disagreement without automatic retries.
- 2026-12-26T21:28Z checked: Report any difference between what Search, the open page and the completed job allow, with reproducible evidence and a bounded private correction if needed. Keep the actual installation and service verification in T1766.
- 2026-12-26T21:28Z My final replay reproduced 12 failures in the 18 expanded controls before the patch. With the correction, all 277 checks passed, including those 18, 173 Store and 22 Kit service tests. Strict types, nine controller checks and the 33-package lock check passed.
  - The current action issued zero Install requests during disagreement. Both windows retained the completed job with its source unconfirmed. This needs one shared refresh controller for all windows.
- 2026-12-26T21:29Z done

## Result

Two readers could hide an old result in Search but keep Install available on its open page. The private correction disabled that action, withheld disputed source confirmation and preserved the completed job. An unaffected source remained available.

All 277 generated and existing tests passed. Share one refresh controller across windows. T1766 covers integration and installed checks. A change after the last observation remains outside the comparison.
