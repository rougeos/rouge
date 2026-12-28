---
id: T1727
title: Store — Read saved listings only from a current enabled source
status: done
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:06Z
parent: T892
---

## Goal

Implement the read side of the Store’s SQLite search index (D538). Use the latest inventory for each source. Keep a good result through a failed refresh of the same source. Stop showing its rows immediately when the source is disabled, replaced or no longer verifiable, even if the old writer commits later.

T1725 saw two subscribers retain a withdrawn page. Use the existing catalog selection and Kit database. The catalog parser remains an independent choice in T1003. Keep the change private until the T1707 interface and tests agree.

## Done when

- [x] Share a complete saved result across two subscribers and a restart. Show correct pages and counts for two sources even when a hidden source would take the whole page. Test same-name replacement, an unavailable inventory and a late commit.
- [x] Retire older selections and icon references without discarding an unaffected source. Use the Store matcher, current language and architecture. A saved listing cannot confirm an install offer. Measure the first page and repeated searches with published input.

## Log

- 2026-12-26T17:17Z started
- 2026-12-26T17:20Z The T1707 AppSource decoder at 81f7efcfb matches base/joint-2. Testing it in a private archive with the Store sources at db2c5cf12. The controller will accept only the current List and match enabled source, catalog and branch before ranking and limiting pages. T1728 will coordinate Watch and List.
- 2026-12-26T17:22Z The private controller now joins List-approved catalog keys to SQLite before counting and limiting. It shares normalization, branch selection and icon ownership with the Store matcher. Strict Store types and controller structure pass with the T1707 decoder overlaid in scratch.
- 2026-12-26T17:24Z Mounted two readers over one live database. A hidden source that filled 24 slots no longer displaced the other source. A late commit, changed mark or branch, and unavailable List all held the old rows back. A fresh List with unchanged marks after failed Refresh reused both results. Reopen followed new List order. Current Look identified a different branch and late icon release ran once.
- 2026-12-26T17:24Z checked: Share a complete saved result across two subscribers and a restart. Show correct pages and counts for two sources even when a hidden source would take the whole page. Test same-name replacement, an unavailable inventory and a late commit.
- 2026-12-26T17:26Z Offline T1725 input matched the existing Store on 395 page comparisons in two languages, including every empty-query row. One query run served both readers. When integrating T1652, the newer default open mark in the upstream tests changed seven controls. The same seven failed without the index. T1728 will make the intended observations explicit in those controls.
- 2026-12-26T17:26Z checked: Retire older selections and icon references without discarding an unaffected source. Use the Store matcher, current language and architecture. A saved listing cannot confirm an install offer. Measure the first page and repeated searches with published input.
- 2026-12-26T17:26Z I independently replayed the two-reader index. All 395 pages agreed with the previous matcher, including counts and order for 3,429 entries in each language. On four reopens both first pages were available after 4.6 to 5.9 ms within the running test process. Changed searches took a median 6.7 ms in French and 5.5 ms in English.
  - The 147 Store cases passed with the new reader. All 155 passed with the earlier T1652 test setup. The combination with the newer service fixtures needs the T1728 adjustment.
- 2026-12-26T17:26Z blocked: Keep the reader private until the current Watch and List work in T1728 is reviewed and the T1707 service fields are available on main. Verify the combination on Linux before landing.
- 2026-12-26T17:27Z Private candidate ready for review. With T1707 public reader and matching fixtures, all 147 Store tests, strict types and controller checks passed. Two readers showed the first saved page in 7–8 ms. Across 48 changed queries per language the medians were 7.0 and 6.6 ms, with no new SQL for 32 unchanged rerenders. These are mounted local readings with warmed files. No worker, parser or screen change.
- 2026-12-26T19:36Z T1760 passed on both reader versions. T1761 confirmed that replacing a source changes its identity before its local files change. A saved page is withheld by the current reader. T1765 covers the separate risk of attributing old files to the new source during a fresh import.
- 2026-12-26T20:40Z unblocked: T1707 is on main in 0fac40097. T1760 now checks both Store changes together.
- 2026-12-26T20:40Z blocked: Waiting for the combined branch in T1760 and the two Linux checks. Keep new catalog imports separate until T1765 and T1766.
- 2026-12-26T20:45Z The reader in df5f52d67 matched 395 pages from 3,429 listings in two languages on the merged dependencies. Sent with 762f11d3a for Linux verification.
- 2026-12-26T20:48Z Kit accepted the saved reader for build 32. Confirmed that cd79d1cb4 matches the reviewed Store and dependency lock. The Linux checks run with the first Watch correction in T1728.
- 2026-12-26T20:59Z I checked both Linux summaries for 1e7f1ae9c, arm64 52006506299 and x86_64 52006511815. On each, all 164 Store and 58 live query tests passed. Of 141 system tests, 140 passed and one needed a user service manager. No failures.
  - The Store and lock file match 762f11d3a. The full tree matches the Kit 32 candidate 97a052ea8.
- 2026-12-26T20:59Z blocked: Waiting for Kit to land build 32. New catalog imports are separate in T1765 and T1766.
- 2026-12-26T21:06Z unblocked: Kit 32 landed on main. I verified the signatures of e3cdce65a and 29a9b5617. Apps, Kit, the compositor and both package manifests match the Linux test tree at 1e7f1ae9c.
- 2026-12-26T21:06Z done

## Result

The saved Store search now checks the current enabled source before offering a result. The comparison matched 395 pages from 3,429 entries in two languages. T1765 and T1766 still cover the origin of newly imported catalogs.
