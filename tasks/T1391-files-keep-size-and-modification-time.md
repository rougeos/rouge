---
id: T1391
title: Files — Keep size and modification time with the right folder entry
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T1130
---

## Goal

The three browser views share one listing. A request for more detail needs a size and modification time for the same entry without blocking the first names. T1130 found that an edit can leave the folder timestamp unchanged.

Check the live folder cache and change notifications. Keep an empty file distinct from an unreadable file. Leave sorting preferences and screen changes to their own reviews.

## Done when

- [x] Use generated folders and actual change notifications. Check in-place edits, replacement at the same name, delayed replies, two readers and leaving the folder. Measure what a demand for details adds to a plain visit.
- [x] Prepare a minimal reusable nonvisual path if the existing cache can support it. Report any missing Kit facility with a reproducible case. Review and check both Linux targets before landing production changes.

## Log

- 2026-12-24T10:27Z started
- 2026-12-24T10:28Z The existing watch can refresh a text file without replacing the listing. Its unchanged stamp and reused row must not preserve an old size.
  - Trying one no-follow lookup per requested entry for size and modification time, keeping details separate from the plain listing. Only regular files get a logical size.
- 2026-12-24T10:31Z Three Mac repeats passed the focused generated controls. A delayed read started before a text edit, one reader left, and the remaining reader received 6 bytes without ever seeing the stale 3. A date-only change arrived on that same listing.
  - Replacing a file retired the earlier subscription despite row reuse. With watches disabled, replacing the parent during a read returned unknown. A static count control disables watch events from fixture setup, while edit and replacement use real watches.
- 2026-12-24T10:36Z A fresh visit with a withheld watch event retired the old details despite reusing the same row. A new reader arriving during a held lookup and the remaining reader both received only the revised value.
  - Nine rotating Mac trials on 12,000 generated names had medians of 12.99 ms before and 13.11 ms with the candidate. Neither made extra child lookups. Two readers of 24 rows shared 24 lookups, taking 0.56 ms median after the names arrived.
  - The candidate passed strict Files types, 34 cache checks with 16 platform skips, three focused repeats and an additional watcher control. An edit reported under another hard-link name can stay unseen until renewed demand. Both Linux targets and review remain open.
- 2026-12-24T10:36Z checked: Use generated folders and actual change notifications. Check in-place edits, replacement at the same name, delayed replies, two readers and leaving the folder. Measure what a demand for details adds to a plain visit.
- 2026-12-24T10:36Z I checked invalidation, row reuse, and the no-follow file reads. Signed 1616839f8. On Linux arm64 the seven new checks passed in the full run and three repeated runs. The test with a literal escape next to a byte name used actual Linux paths.
  - T1399 measures what remains in progress during scrolling and sorting. This does not connect the window yet.
- 2026-12-24T10:36Z blocked: Awaiting the combined Kit checks on both Linux targets and comparison with main.
- 2026-12-24T10:38Z T1399 found that changing to twelve disjoint sets of visible rows during held replies can keep twelve directory handles open until those replies return. No stale publication was observed. I asked Kit to hold this change while we check a limit on outstanding batches.
- 2026-12-24T10:43Z Kit can take 1616839f8 together with the T1400 limit in 4884316f4. Linux arm64 passed the eight checks four times with both changes.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified 1616839f8 in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Prepare a minimal reusable nonvisual path if the existing cache can support it. Report any missing Kit facility with a reproducible case. Review and check both Linux targets before landing production changes.
- 2026-12-24T12:37Z done

## Result

Files can read requested sizes and change times independently of the first listing. T1400 bounds the work across readers. Landed in 6f1f9640f.
