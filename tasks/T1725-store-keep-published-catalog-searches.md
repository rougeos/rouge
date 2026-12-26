---
id: T1725
title: Store — Keep published catalog searches current across a background replacement
status: done
owner: Store index agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:13Z
parent: T892
---

## Goal

T1697 compared generated entries in SQLite. T1723 produced actual catalog rows, including duplicate branches, translations and shared icons. Check whether a Store reader using the current Kit can publish those rows in batches while people search the previous index.

Use the saved records from the offline trial. Keep the index independent of the reader choice in T1003. Limit this to private data checks.

## Done when

- [x] Compare the live and reopened index with the Store’s existing branch selection, exact build, icon and search results in both languages. Include a change of language and a search while an old import ends late.
- [x] Verify that two readers see only complete results. Follow a background commit immediately with an unrelated local write. Cover interruption and a source that becomes unavailable. Distinguish simulated source changes from the installed service.
- [x] Measure the time to the first 24 rows, time to a visible replacement, peak memory and disk space. Identify which costs come from the Store and which stay outside this check.

## Log

- 2026-12-26T16:59Z started
- 2026-12-26T17:01Z Kit 134515c47 includes T1699. The same-process worker opened the actual LiveDb in its default mode and staged 3,431 saved French Canadian records as 3,430 exact builds and 3,429 chosen rows. The whole and 32-component input bytes and normalized rows matched for each language. QGIS supplies two branches sharing both cached icon names.
- 2026-12-26T17:05Z Both readers kept all 3,430 exact builds and 3,429 selected rows while a worker deleted and partly replaced the index. A local write to an unrelated table immediately after the worker commit brought the first reader and a resubscribed search up to date. A second unrelated write caused zero reruns. The other reader caught up independently.
  - Interruptions after staging and inside replacement preserved the old result. Changing the requested language, disabling a source and adding it again retired old work. These were local controls, not installed service events.
- 2026-12-26T17:05Z checked: Verify that two readers see only complete results. Follow a background commit immediately with an unrelated local write. Cover interruption and a source that becomes unavailable. Distinguish simulated source changes from the installed service.
- 2026-12-26T17:06Z The index agreed with Store for both languages before and after reopening. The comparison included every 24-row page of both catalog and alphabetical order, every exact build, 6,854 selected icon declarations and 23 searches. The French search for gestionnaire found 38 rows and the English search found none.
  - QGIS kept exact lts and stable lookups while both branches lost the shared icon names. In a generated conflict, a late duplicate suppressed stable without promoting lts. Its claim also removed two conflicting icon declarations from a different app.
- 2026-12-26T17:06Z checked: Compare the live and reopened index with the Store’s existing branch selection, exact build, icon and search results in both languages. Include a change of language and a search while an old import ends late.
- 2026-12-26T17:09Z After a worker reserved its commit, cancellation returned false. A simultaneous local disable received SQLITE_BUSY. Both unguarded queries could return 24 complete but obsolete results until the disable committed. Then both returned zero. As in T1697, a view needs to check current source availability independently of SQLite.
- 2026-12-26T17:09Z Across twelve fresh Mac processes, reopening and decoding 24 alphabetical listings took medians of 1.53 ms in French Canadian and 2.09 ms in US English. Replacements reached both live readers in 843 and 858 ms. All 343 sampled searches over saved indexes were complete, including 70 begun during publication. Shared-machine timing varied significantly between runs.
  - The process with worker and two readers peaked at 138 MiB. The closed index used 7.4 to 7.6 MiB per language. The largest sampled working directory was 29.1 MiB including staging and SQLite journals. T1723 reader and conversion costs were separate. The offline replay and limitations are in build/t1725/review.md.
- 2026-12-26T17:09Z checked: Measure the time to the first 24 rows, time to a visible replacement, peak memory and disk space. Identify which costs come from the Store and which stay outside this check.
- 2026-12-26T17:13Z Independently replayed the 11 lifetime and six equivalence observations. Both outputs matched the saved files byte for byte. I saw 144 complete timed searches on reopen including 30 during publication. Median opening to 24 rows took about 1 ms in both languages. Refresh took 309 to 315 ms here, faster than the first run.
  - I confirmed the negative control. An accepted withdrawal can arrive after a worker reserves its commit. Both unguarded readers retained 24 obsolete results while the local disable was busy. Hide them from the current inventory immediately, independently of the index writer.
- 2026-12-26T17:13Z done

## Result

The live and reopened index matched both catalogs. A complete search page can outlast its source. Check the current source before presenting a page or accepting a selection. This was an offline database check on macOS.
