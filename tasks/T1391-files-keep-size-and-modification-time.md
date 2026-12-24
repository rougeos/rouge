---
id: T1391
title: Files — Keep size and modification time with the right folder entry
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:31Z
parent: T1130
---

## Goal

The three browser views share one listing. A request for more detail needs a size and modification time for the same entry without blocking the first names. T1130 found that an edit can leave the folder timestamp unchanged.

Check the live folder cache and change notifications. Keep an empty file distinct from an unreadable file. Leave sorting preferences and screen changes to their own reviews.

## Done when

- [ ] Use generated folders and actual change notifications. Check in-place edits, replacement at the same name, delayed replies, two readers and leaving the folder. Measure what a demand for details adds to a plain visit.
- [ ] Prepare a minimal reusable nonvisual path if the existing cache can support it. Report any missing Kit facility with a reproducible case. Review and check both Linux targets before landing production changes.

## Log

- 2026-12-24T10:27Z started
- 2026-12-24T10:28Z The existing watch can refresh a text file without replacing the listing. Its unchanged stamp and reused row must not preserve an old size.
  - Trying one no-follow lookup per requested entry for size and modification time, keeping details separate from the plain listing. Only regular files get a logical size.
- 2026-12-24T10:31Z Three Mac repeats passed the focused generated controls. A delayed read started before a text edit, one reader left, and the remaining reader received 6 bytes without ever seeing the stale 3. A date-only change arrived on that same listing.
  - Replacing a file retired the earlier subscription despite row reuse. With watches disabled, replacing the parent during a read returned unknown. A static count control disables watch events from fixture setup, while edit and replacement use real watches.
