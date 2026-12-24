---
id: T1130
title: Files — Measure how soon a large folder can sort by date or size
status: queued
owner: Files listing agent
area: apps
created: 2026-12-24
updated: 2026-12-24T00:19Z
parent: T775
---

## Goal

Find a recent download or the largest file without remembering its name. The comparison in T1125 also identified modification date and size as helpful when comparing a replacement with the existing file.

Try the data path for this operation independently of how a view remembers its sort. Keep first open fast under D91. Limit the trial to generated files and private scratch work.

## Done when

- [ ] Compare existing entry facts and the authoritative source of file size and modification time. Respect original filename keys, unknown values and directory grouping. Keep scope separate from the storage decision in T637.
- [ ] Measure a generated large listing. Record time to first rows and to a complete sort, work per entry, cache and invalidation costs. Check a changed item, two names that look alike, and a selection followed through the sort.
- [ ] Recommend the smallest change that exposes the information without holding up opening a folder. Report any missing support to the relevant team and schedule the interface in a separate design round.
