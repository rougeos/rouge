---
id: T1735
title: Files — Reuse checked List thumbnails after signing out
status: in-progress
owner: Files thumbnail agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:41Z
parent: T524
---

## Goal

T524 uses memory for visible rows. D507, D513 and D533 call for keeping recently used thumbnails across sign-outs in Files’ own cache. Connect the checked thumbnail store from T1437 to the folder provided by Kit T757. Keep the two existing background slots and let Quick Look start immediately.

Keep the first implementation private. Use an adjustable trial budget from T1433 to measure reuse and storage cost. The owner’s size examples did not settle a default.

## Done when

- [ ] Reopen over generated images and show that a cache hit avoids decoding only after the current original is checked. Cover a replacement, an edit, loss of access, different scales, cancellation and an unreadable cache. No cache directory means memory only.
- [ ] Evict the least recently used entries by space. Measure file and journal bytes, time to the first listing and first correct image on a cold and warm start. A failed or delayed write must not block browsing or expose a stale image.

## Log

- 2026-12-26T17:33Z started
- 2026-12-26T17:36Z Kit exposes the app cache location, opened file facts, checked pixels and decoding. The existing List reader already checks the original twice and limits lookups and saves across readers. Trying a lazy SQLite worker for this private comparison, with its own file and an adjustable limit. No change to window storage or Quick Look.
- 2026-12-26T17:38Z Strict Files types pass. Kit’s production bundler built Files and the isolated worker export. The minified probe left the cache empty until first use, stored 18 bounded examples and reopened the last three in a 16 KiB file. No disk journal was present. Checking runtime and failure behavior next.
- 2026-12-26T17:41Z The first offline arm64 sweep compared three fresh processes per size and mode. Across 432 generated JPEG visits every result matched ordinary decoding. Reopening saved 21–23 of 24 decodes, with two reads and one pending save still bounded. Worker startup slowed the first image but the full page finished sooner. The focused Mac pass has 131 passes and 19 platform skips. Checking final byte limits and failures.
