---
id: T1130
title: Files — Measure how soon a large folder can sort by date or size
status: in-progress
owner: Files listing agent
area: apps
created: 2026-12-24
updated: 2026-12-24T00:25Z
parent: T775
---

## Goal

Find a recent download or the largest file without remembering its name. The comparison in T1125 also identified modification date and size as helpful when comparing a replacement with the existing file.

Try the data path for this operation independently of how a view remembers its sort. Keep first open fast under D91. Limit the trial to generated files and private scratch work.

## Done when

- [x] Compare existing entry facts and the authoritative source of file size and modification time. Respect original filename keys, unknown values and directory grouping. Keep scope separate from the storage decision in T637.
- [x] Measure a generated large listing. Record time to first rows and to a complete sort, work per entry, cache and invalidation costs. Check a changed item, two names that look alike, and a selection followed through the sort.
- [ ] Recommend the smallest change that exposes the information without holding up opening a folder. Report any missing support to the relevant team and schedule the interface in a separate design round.

## Log

- 2026-12-24T00:21Z started: Tracing how Files and Kit obtain entry facts and what invalidates them before measuring a generated listing.
- 2026-12-24T00:22Z FolderCache lists exact keys and kinds. Kit identifies selected names only. Linux uses name_to_handle_at and opaque identity survives in-place edits.
  - Size in bytes and modification time in nanoseconds can share one no-follow stat on each exact entry of a pinned folder. Keep folders grouped, leave unsupported values unknown and keep previews and access checks independent.
  - A normal text file edit can retain the same snapshot. Checking that case in the trial before proposing how to invalidate facts.
- 2026-12-24T00:22Z checked: Compare existing entry facts and the authoritative source of file size and modification time. Respect original filename keys, unknown values and directory grouping. Keep scope separate from the storage decision in T637.
- 2026-12-24T00:25Z The first generated sample used the real cache and name order. Editing a .txt received a watch event, preserved the directory stamp and listing, and sent no row notification.
  - The trial compares normal opening, waiting for a full worker scan and sorting after opening with either two Node lookups in flight or a single worker in 256-entry chunks.
- 2026-12-24T00:25Z 12 rotating trials per approach on macOS arm64 with 12,000 entries and a warm filesystem. Median time to Name rows was 53.35 ms today, 128.43 ms waiting for a worker to sort Modified, or 52.12 ms showing Name first. The latter finished Modified at 131.78 ms. Two async lookups at once took 612.04 ms.
  - All five edits delivered watch events with the same folder stamp, same listing and no subscriber notification. Checking one exact item and sorting matched a full reread, median 9.29 vs 105.99 ms after the ordinary watch refresh.
  - Sort work on the main thread reached 29.12 ms. Trying the sort on the same worker.
- 2026-12-24T00:25Z checked: Measure a generated large listing. Record time to first rows and to a complete sort, work per entry, cache and invalidation costs. Check a changed item, two names that look alike, and a selection followed through the sort.
