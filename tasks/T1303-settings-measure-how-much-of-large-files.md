---
id: T1303
title: Settings — Measure how much of Large Files the storage pane needs at once
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:26Z
parent: T802
---

## Goal

Settings currently checks every personal file and sorts the whole list before it can show the first few rows. Measure what that costs and what OS T803 needs to provide for a short first answer. T1270 already checked how hard links and shared disk space affect totals.

Use generated names and readings only. Keep this a private comparison. Do not scan Home, change the preview, decide the ranking or prescribe a service format.

## Done when

- [x] Measure the current calculation and the size of a generated answer for small and large collections. Compare with a short first result that preserves account totals and allows later rows. Report equipment, sample sizes and limits of the comparison.
- [x] Check ties, hard links, sparse files, missing readings and a replaced account or listing between pages. Capture what Settings needs for stable navigation and what remains a design or OS decision.

## Log

- 2026-12-24T07:19Z started
- 2026-12-24T07:20Z At e06de3a27 the pure Settings report checks uniqueness across all entries and filters both size readings before a stable descending sort. Account totals already arrive separately. The T802 example shows three file rows and decides whether there are more from the array length.
  - Kit’s generic service reader allows 1 MiB per answer by default. The method can override it. I will compare generated compact answers with that boundary and check it in the actual reader with an in-memory transport. There is no T803 method to measure yet.
- 2026-12-24T07:22Z Generated Kit answers reached the default service reader limit at 7,922 short rows and 907 longer Unicode rows. A 1,048,576-byte answer succeeded. One additional byte returned unknown, tooLarge. A larger per-method allowance accepted it. These are examples with a generated envelope, not T803’s eventual format.
  - Three vs four equal-size matches gave identical leading rows. A separate indication of more rows kept the fourth discoverable. Across 260 tied entries changing the listing order after the first three duplicated three and skipped three with a bare offset.
- 2026-12-24T07:25Z Two bounded Mac runs on Apple M5 arm64, Node 26.15.1, measured 6, 1,000, 10,000 and 100,000 generated entries. At 100,000 the current calculation took 24.37 and 25.38 ms median over seven samples. Already ordering all rows reduced that to 11.64 and 11.03 ms. Compact generated input fell from 13,231,659 bytes to 906 for three entries and the independent account figures.
  - A single pass selecting three while checking all IDs took 3.94 and 3.84 ms, with storage for every ID. Eventual pages reproduced every row and summary, but an ordered reading must still be available. Measurements exclude scanning, transport and drawing.
- 2026-12-24T07:25Z checked: Measure the current calculation and the size of a generated answer for small and large collections. Compare with a short first result that preserves account totals and allows later rows. Report equipment, sample sizes and limits of the comparison.
- 2026-12-24T07:25Z All ten saved T1243 stages retained their independent totals and order through the final page. Alias and Original crossed the first boundary with distinct IDs. Sparse came last by allocation and first by logical size. Partial readings kept known zero. Three known and two missing gave no further ranked rows but still required partial coverage.
  - The controlled reader invalidated earlier pages on account, permission, listing and same-label changes, even with equal totals. OS needs to establish that freshness, a stable order across ties, row identity separate from hard-link grouping, coverage, more rows and encoded byte bounds. Design still owns ranking.
  - Replay with bash build/t1303/replay. The README gives the pinned revisions and limitations. No service, real directory, preview or product change.
- 2026-12-24T07:25Z checked: Check ties, hard links, sparse files, missing readings and a replaced account or listing between pages. Capture what Settings needs for stable navigation and what remains a design or OS decision.
- 2026-12-24T07:25Z blocked: Awaiting Apps review of the two comparison runs and handoff for OS T803.
- 2026-12-24T07:26Z I checked the file digests, repeated all ten readings and sent the findings to OS T803. My 100,000 entry run measured 29.43 ms for the current calculation and 4.40 ms selecting three with all IDs checked. The full set across all pages was 13,261,388 bytes.
  - A small first answer defers the need to receive all rows. It does not remove the work of establishing the order for later pages.
- 2026-12-24T07:26Z done

## Result

In the generated comparison Settings retained the account totals and leading three files in 906 bytes. I reproduced ties, stale pages, missing measurements and the encoded size limit. OS T803 has the requirements for stable navigation. No product change or live scan.
