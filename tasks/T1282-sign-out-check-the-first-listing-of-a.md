---
id: T1282
title: Sign-out — Check the first listing of a new batch after the old entry closes
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T06:31Z
parent: T1257
---

## Goal

T1280 replayed the Files queue with the worker in 44be56b68 and a controlled service. A new batch can be absent from the desktop list for much longer than the initial 100 ms. Local Quit still works.

First copy starts at 0 ms. Its entry arrives near 100 ms. Finish it at 160 ms. Start a separate copy at about 200 ms. The first entry has gone, and the new one is requested only around 1,100 ms. A second copy lasting 445 ms had no entry. This affects Files and could also affect a failed save in Notes.

## Done when

- [ ] Distinguish a text refresh on a live entry from the first listing of new work after a clear. Check whether the one-second service limit should apply across the break and document the actual guarantee for apps.
- [ ] If the timing changes, verify a new batch with the same text and one with a different count. Keep rapid short saves cheap and local Quit immediate. Coordinate the sign-out case with OS T859.

## Log

- 2026-12-24T06:31Z OS confirmed the base has no equivalent one-second limit on new requests. OS T859 will include a second batch starting just after the first. The list decides whether to ask. The app still receives the normal session end.
