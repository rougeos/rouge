---
id: T1723
title: Store — Try reading a catalog in batches with the system library
status: done
owner: Store reader agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:00Z
parent: T1003
---

## Goal

On the published T1721 catalog, AppStream used about 433 MiB for a whole read. The streaming trial needed much less but produced different results. Check whether a small adapter can reuse the system library for individual listings or batches and avoid holding the entire catalog in memory.

Use the same local input and the same Store fields. Keep this independent of decisions about packaging and the signed Store.

## Done when

- [x] Compare the listings, translations, cached icons and search results with a whole read using the same library. Check that the catalog’s own context is preserved. Report any differences.
- [x] Measure time and peak reader memory on the same host and compare what reaches SQLite. Check that a failed or cancelled import keeps the previous version. If the API cannot represent this, explain why with a small example.

## Log

- 2026-12-26T16:49Z started
- 2026-12-26T16:50Z The SDK public catalog API accepts complete XML in memory. I will use the existing Expat stream reader to find complete component boundaries and repeat the original root bytes for each batch. This keeps the catalog metadata and the AppStream component parser. Testing output and context against the whole read.
- 2026-12-26T16:53Z The first 1, 32 and 128 component batches returned the same 4,993,388 fr-CA bytes as the whole 1.1.6 read. Pilot reader peaks were 20–28 MiB for batches, 431 MiB whole. The generated catalog retained origin, architecture, priority, media base URL and locale on each call. Checking repeated readings, actual Store matching and SQLite.
- 2026-12-26T16:55Z The library exported identical bytes from the whole catalog and from every batch size in both languages. SQLite held the previous generation and digest during cancellation after 128 inserts, malformed XML after 160 inserts, and a refusal for an oversized entry. The successful import advanced the generation.
  - The separate normalization script initially picked up the SDK Expat instead of Python’s own version. The Linux replay now scopes that library path to the reader steps. Repeating before reporting the Store search comparison.
- 2026-12-26T16:57Z The second run waited about 2 minutes 50 seconds for a shared Linux slot. The first four rotated measurements showed lower memory at every batch size, with greater elapsed time. The repeat will also confirm how much timing varies with other jobs.
- 2026-12-26T16:58Z The complete repeat passed with 3,429 search results, 3,430 exact builds, 6,854 eligible cached icon references and identical results for twelve queries per language. Reopening SQLite reproduced the same French Canadian results.
  - With up to 32 components, median reader memory fell from 433 to 25 MiB in the first run and 431 to 24 MiB in the repeat. Median time rose from 626 to 999 ms and from 1,250 to 1,992 ms. Other jobs affected timing. The adapter leaves interpretation with AppStream. These are local arm64 results with the SDK minimal 1.1.6 build, independent of packaging.
- 2026-12-26T16:58Z checked: Compare the listings, translations, cached icons and search results with a whole read using the same library. Check that the catalog’s own context is preserved. Report any differences.
- 2026-12-26T16:58Z checked: Measure time and peak reader memory on the same host and compare what reaches SQLite. Check that a failed or cancelled import keeps the previous version. If the API cannot represent this, explain why with a small example.
- 2026-12-26T17:00Z Independently compiled and ran the private adapter on arm64 Linux. The build waited about 3 minutes 20 seconds for a slot. All four modes returned the same component context and listing bytes in both languages. The Store matched 3,429 rows, 3,430 exact builds, 6,854 cached icon references and 12 queries in each locale.
  - Whole and up-to-32 reads took median 1,286 and 1,683 ms. Peak memory was 433.0 and 24.3 MiB for the reader alone. Cancel at 128 rows, malformed XML at 160 and an oversized entry all preserved the previous SQLite generation for a second and reopened reader. T1725 checks the actual reactive index.
- 2026-12-26T17:00Z done

## Result

Small batches kept AppStream’s output intact in both languages and reduced median reader memory from about 432 MiB to 24–25 MiB at 32 components per batch. Reading took longer. The three interrupted or rejected imports preserved the previous data.

This trial used the arm64 SDK’s minimal build and local files. The shipping choice is open in T1003.
