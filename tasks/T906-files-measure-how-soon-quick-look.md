---
id: T906
title: Files — Measure how soon Quick Look requests a picture after selection
status: done
owner: t643-preview-window
area: apps
created: 2026-12-23
updated: 2026-12-23T16:23Z
parent: T650
---

## Goal

Kit T102 measured a slowdown when stepping past the bottom of a visible list. Isolate the time Files spends between a selection and a picture request. Use generated data and keep the T650 design unchanged.

Measure the Files controller separately from drawing, scrolling and decoding. Kit is checking the scrolling path in parallel.

## Done when

- [x] Exercise the actual selection and picture request code for 1, 100 and 12,000 entries. Record normal changes and boundary steps where possible. Describe any simulated parts and how to repeat the measurement.
- [x] Report the measured contributions and any gaps to T102 and T389. Route a demonstrated delay to the layer that can fix it.

## Log

- 2026-12-23T16:13Z started: Measure the Files selection, SQLite write and first picture request on generated listings, separately from Kit scrolling and drawing.
- 2026-12-23T16:14Z Using T903 0c2fc9c4c on joint Kit. That revision includes the T102 reader with a controllable picture callback. The current main panel still reads encoded bytes.
  - Measure one selected row per step in each listing size. Connect the controller hooks headlessly, keep the SQLite write and folder checks, then simulate moving the visible range by one row. T903 separately timed many selected names together.
- 2026-12-23T16:16Z First 1,600 measured changes through usePictureReadBy. A shift of 1 in a 20-row range caused exactly 1 additional background request per step. Each SQLite selection was read back after the timed path.
  - With the proof path on, 12,000 entries took 0.53 ms median and 1.22 ms p95 steady, 0.55 and 2.19 at the simulated edge. No measured step reached 10 ms. This Mac trial uses Node file opens and generated identity replies. There is no native scroll, drawing or image decode.
- 2026-12-23T16:16Z Reviewed the measurement code. Sent the preliminary 1,600 changes and their limits to Kit, T102 and T389. Kit separately measured 9–11 ms from render to frame report with no scrolling and 32 ms when scrolling. The time that the pixels became visible remains unverified.
- 2026-12-23T16:17Z Two independent local runs, 3,200 timed steps. With proof enabled the pooled medians and p95 in milliseconds were 0.56 / 1.65 for one entry, 0.42 / 1.05 steady and 0.47 / 0.84 at the simulated edge for 100, 0.70 / 1.58 and 0.71 / 1.75 for 12,000. Maximum 9.87 ms.
  - At the largest edge the SQLite transaction took 0.09 / 0.28 ms. No reproduction of the 100 ms delay. Preparing an isolated trial branch from 0c2fc9c4c for a Linux native check requested by the coordinator.
- 2026-12-23T16:20Z Signed trial 41a911b85 from 0c2fc9c4c on local kit/t906-files-timing. The new standalone benchmark is excluded by the normal test glob.
  - The controlled Mac run confirmed 30 summaries covering 1,800 timed changes and successful proof readbacks. Its substitute file access adds overhead, so use the two earlier Mac runs for estimates. The coordinator will handle the Linux trial and Kit handoff.
- 2026-12-23T16:20Z blocked: The arm64 native Files measurement gh-51380146351 is running on 41a911b85 with the Kit modules from 51375569159. Check by 16:32 UTC.
- 2026-12-23T16:22Z unblocked: Reviewed the arm64 run output, all 30 groups and the signed trial source. Sent the native results and limitations to Kit, T102 and T389.
- 2026-12-23T16:22Z Reproduce from kit/ on kit/t906-files-timing at 41a911b85 with the Linux addon from 51375569159. Run node ../apps/files/test/quickLook.bench.mjs. The standalone trial checks each saved name, identity when enabled, foreground request and the extra background request as the visible range changes.
  - Verified gh-51380146351 on arm64. One warm-up and three measured passes of 60 per case. The slowest of 1,800 changes took 2.108 ms. With proof on, median selection to request was 0.277–0.286 ms for one entry. At 100 entries it was 0.273–0.342 ms steady and 0.322–0.347 ms at the edge.
  - At 12,000 entries the median was 0.265 ms steady and 0.308–0.310 ms at the edge. The 95th percentile at the edge was 0.335–0.354 ms. Native file access and SQLite ran. The harness moved a 20-key range by one, without scrolling a real table, drawing or decoding.
- 2026-12-23T16:22Z checked: Exercise the actual selection and picture request code for 1, 100 and 12,000 entries. Record normal changes and boundary steps where possible. Describe any simulated parts and how to repeat the measurement.
- 2026-12-23T16:22Z checked: Report the measured contributions and any gaps to T102 and T389. Route a demonstrated delay to the layer that can fix it.
- 2026-12-23T16:23Z done

## Result

Measured and recorded on main in 9a84ce79f. Of 1,800 native Linux selections, all reached the Quick Look picture request within 2.108 ms. T389 has the separate scrolling and presentation evidence. The trial ends before decoding or drawing.
