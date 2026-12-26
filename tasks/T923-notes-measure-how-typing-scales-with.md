---
id: T923
title: Notes — Measure how typing scales with library size
status: done
owner: Notes data agent
area: apps
created: 2026-12-23
updated: 2026-12-23T16:59Z
parent: T496
---

## Goal

The T496 Notes controller reads a short preview for every note in the library. A change after the first 120 characters can refresh that list even if none of the previews change.

Measure the synchronous edit path for this controller with generated libraries and ordinary text, including edits inside and outside the preview. Use the same rendered controller each time. Keep the saved note authoritative and the editor and list current in the same cycle (D501, spec 10).

This is independent of the T496 layout review. Leave the registered preview and storage format untouched.

## Done when

- [x] Record the time from the edit callback to a committed list and editor for a small and a large generated library. Separate SQLite time and rows read from rendering work where possible.
- [x] Check immediate consistency, query reuse, a burst of edits and a failed write. Compare any promising improvement in isolation and report the tradeoffs before changing the data model.

## Log

- 2026-12-23T16:53Z started
- 2026-12-23T16:53Z Confirmed the signed design source uses a summary query and a selected-note query on the same table. The existing two-reader test checks reuse but does not measure the time or rows per edit.
- 2026-12-23T16:54Z Initial 80 edits per case showed one summary query, one selected query and one controller render per successful edit. Editing past the preview kept the list reference yet read every summary. With 3,000 notes, the median was 5.94 ms past the preview, p95 116.91 ms. Repeating to check variability.
- 2026-12-23T16:54Z checked: Record the time from the edit callback to a committed list and editor for a small and a large generated library. Separate SQLite time and rows read from rendering work where possible.
- 2026-12-23T16:55Z Repeated on arm64 macOS with Node 26, file-backed SQLite and the same React controller mounted through 80 edits per case. Time ends at the layout effect, excluding visual layout and paint.
  - At 50 notes, median and p95 in ms were 0.23 and 0.47 inside the preview, 0.20 and 0.47 beyond. At 3,000 notes, 6.04 and 33.66 inside, 5.86 and 82.53 beyond.
  - Beyond the preview at 3,000 notes, the list SQLite call including JS rows took 3.92 ms median, all SQLite calls 4.04 ms, after callback 0.11 ms. Wall tails varied widely, process CPU p95 was 6.10 ms.
- 2026-12-23T16:55Z The two readers shared every query. Ten edits beyond the preview read 30,000 summaries, with ten writes and one render per reader. A rejected write kept the draft and prior list without publishing. Retry updated both together.
  - In isolation, refreshing summaries only for a changed title or preview cut the 3,000-note median and p95 beyond the preview to 0.17 and 0.63 ms. The editor reread each time. Inside the preview still cost 6.91 and 55.20 ms.
  - The experiment relies on each local writer explicitly reporting summary changes. Another writer reporting only the notes table could leave the list stale. Sent findings for review. No changes to product code, storage format or preview.
- 2026-12-23T16:55Z checked: Check immediate consistency, query reuse, a burst of edits and a failed write. Compare any promising improvement in isolation and report the tradeoffs before changing the data model.
- 2026-12-23T16:59Z Reviewed the samples and the isolated query change. The 3,000-note test spent a median 3.92 ms fetching the list alone on an edit beyond the summary. Do not ship the synthetic dependency. T924 will keep the notes table dependency and try fetching fewer rows.
- 2026-12-23T16:59Z done

## Result

Measured 80 edits per position and library size, verified reuse across two readers and reproduced recovery after a rejected save. The list fetch grows with library size. These timings stop before native layout and paint.
