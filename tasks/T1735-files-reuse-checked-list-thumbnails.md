---
id: T1735
title: Files — Reuse checked List thumbnails after signing out
status: queued
owner: Files thumbnail agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:32Z
parent: T524
---

## Goal

T524 uses memory for visible rows. D507, D513 and D533 call for keeping recently used thumbnails across sign-outs in Files’ own cache. Connect the checked thumbnail store from T1437 to the folder provided by Kit T757. Keep the two existing background slots and let Quick Look start immediately.

Keep the first implementation private. Use an adjustable trial budget from T1433 to measure reuse and storage cost. The owner’s size examples did not settle a default.

## Done when

- [ ] Reopen over generated images and show that a cache hit avoids decoding only after the current original is checked. Cover a replacement, an edit, loss of access, different scales, cancellation and an unreadable cache. No cache directory means memory only.
- [ ] Evict the least recently used entries by space. Measure file and journal bytes, time to the first listing and first correct image on a cold and warm start. A failed or delayed write must not block browsing or expose a stale image.
