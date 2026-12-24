---
id: T1439
title: Files — Bound thumbnail work while the cache is slow
status: done
owner: Files thumbnails agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:21Z
parent: T524
---

## Goal

T1437 hands off a copy of the decoded pixels without waiting for a cache write. A busy drive might leave writes waiting while more pictures scroll by. Measure what can accumulate and keep visible work independent of storage.

Use an injected temporary store only. Do not select an eviction rule or change the view.

## Done when

- [x] Measure how many writes and pixel bytes can wait across queues or windows when the store stops replying. Check that images still display and the originals close.
- [x] If work can grow without a bound, prepare a small correction and a regression for a slow or rejecting store. Confirm saves resume after it recovers, and keep the normal path unchanged.

## Log

- 2026-12-24T12:22Z started
- 2026-12-24T12:23Z The signed worktree is at 24e6d0744. The existing two background slots cover reads only. I will hold all write promises open across two scrolling windows, count their live pixel buffers, then settle or reject them to check recovery. A separate stalled lookup will distinguish this from a blocked read.
- 2026-12-24T12:24Z On 24e6d0744 two headless useQuickLookItem windows accumulated 24 more unresolved writes per Grid page. Six pages per window reached 144 buffers and 15,925,248 bytes. Thirty individual selected pictures per window reached 60 buffers and 29,719,200 bytes.
  - Each page reached publication with zero originals open. These are byte lengths of actual RGBA arrays held by an injected store. The native Linux JPEG helper and native image registration ran on generated files.
  - For comparison a lookup that ignored abort held both background slots and two open files until its promise settled. This is a separate read case. The write correction will allow one pending save per shared store and skip new saves without waiting.
- 2026-12-24T12:24Z checked: Measure how many writes and pixel bytes can wait across queues or windows when the store stops replying. Check that images still display and the originals close.
- 2026-12-24T12:26Z In the separate T1437 worktree, one outstanding write per store now covers both windows, including replacement queues. Busy saves are skipped. A rejection or a success admits the next save without replaying skipped work.
  - Grid held 110,592 bytes at peak, selected pictures 495,320. All 192 Grid and 64 selected pictures appeared across the slow and recovery pages. All 512 file opens closed and all 256 images released. The last page saved every picture after recovery.
  - All six Linux comparisons reproduced. Strict Files types passed. Six focused suites passed 108 with 28 skipped on macOS. Canceled reads are separate and remain for T1442. No store is enabled by default.
- 2026-12-24T12:26Z checked: If work can grow without a bound, prepare a small correction and a regression for a slow or rejecting store. Confirm saves resume after it recovers, and keep the normal path unchanged.
- 2026-12-24T12:26Z blocked: Prepared the focused diff on 24e6d0744 for Apps coordinator review.
- 2026-12-24T12:27Z I replayed all six combinations on arm64 and matched the archived outputs. Signed fe7f6d037 after checking the one pending save per shared store and the recovery test. The slow read has a separate reproduction in T1442.
- 2026-12-24T12:27Z blocked: Reviewed. Needs the combined Linux run and comparison with main in T1435.
- 2026-12-24T12:38Z unblocked
- 2026-12-24T12:38Z blocked: T1435 is checking the five reviewed changes together in 51586620078 at 080c3257c. Awaiting both Linux results and comparison on main.
- 2026-12-24T13:21Z unblocked
- 2026-12-24T13:21Z Verified fe7f6d037 in the combined change 080c3257c. Run 51586620078 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at efb00ccaa with that build. T1435 records the jobs.
- 2026-12-24T13:21Z done

## Result

Files retains at most one pending thumbnail write per store across windows. A busy store does not block decoding. Landed in efb00ccaa.
