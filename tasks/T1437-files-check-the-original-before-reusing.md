---
id: T1437
title: Files — Check the original before reusing thumbnail pixels
status: done
owner: Files picture agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:21Z
parent: T524
---

## Goal

Connect the existing visible-picture reader to an optional thumbnail source without choosing how long to keep entries. Keep the ordinary path intact with no source. A cache result must pass the same checks as a decode before a row can show it. T939 owns removal and budget policy.

## Done when

- [x] Use the existing safe open, exact filename and folder, requested pixel bounds and facts of that opened file. Cover clean reuse, replacement, in-place edits, missing access, canceled reads and corrupt or unavailable entries. Never publish a rejected image or leak its handle.
- [x] Keep decoding available after a miss. Verify no additional file work in the ordinary path. Exercise the actual controller using generated files and a temporary store, then report the focused checks and which step requires the pending policy. Do not turn on persistence or change a design.

## Log

- 2026-12-24T12:15Z started
- 2026-12-24T12:16Z FolderCache already compares the initial open facts with a fresh open, checks the borrowed file and closes both. I will pass those same facts to the existing reader callback. The optional store can read only after the safe open and receive decoded bytes only after the final check and close.
  - Kit readPixels supplies the checked bytes. The store owns their integrity, and Kit decodedImage checks geometry, length and the image budget. The existing readPicture path remains the default.
- 2026-12-24T12:19Z The worktree now passes strict Files type checking against the pinned workspace packages. Five focused local test files passed 70 checks and skipped 11.
  - The test store confirmed clean reuse with two opens per request, new reads after changing either bound or the original, rejected access before and after lookup, cancellation, malformed entries and failures or stalls while saving. The local tests control file opens, decoding and native image copying. I will repeat with the native arm64 reader and generated JPEGs.
- 2026-12-24T12:21Z Three isolated Linux arm64 replays produced the same results across 15 fresh useQuickLookItem mounts each. The ordinary path and warmed hits both opened and closed the original twice and performed one final file stat. Each warm hit started zero helpers.
  - One generated JPEG had three names sharing one inode and the same timestamps. The raw byte name, its literal escape and its twin in another folder all missed separately. Independent bounds returned 32×24, 192×144 and 406×305.
  - Each replay saw six hits, eight misses and one ordinary decode, including repair of a bad store checksum and rereads after edit and replacement. All 30 regular-file opens closed and 15 native image handles were released. The driver supplied visible rows and an in-memory store. The file binding, pixel registration and JPEG helper were native.
- 2026-12-24T12:22Z Final patch ready from 407d7c262. The optional store is passed by a stable reference. Strict Files types passed. Six focused local suites passed 107 checks and skipped 28, including other platform tests. Cancellation during recheck and failure closing an original released each pending handle. The three native replays matched again.
  - Production still passes no store. The eventual store must verify byte integrity and key equality. Retention and removal await T939. T1439 measures how to bound pending writes. No workflow, window or on-disk cache.
- 2026-12-24T12:22Z checked: Use the existing safe open, exact filename and folder, requested pixel bounds and facts of that opened file. Cover clean reuse, replacement, in-place edits, missing access, canceled reads and corrupt or unavailable entries. Never publish a rejected image or leak its handle.
- 2026-12-24T12:22Z checked: Keep decoding available after a miss. Verify no additional file work in the ordinary path. Exercise the actual controller using generated files and a temporary store, then report the focused checks and which step requires the pending policy. Do not turn on persistence or change a design.
- 2026-12-24T12:22Z blocked: Frozen patch and native replay verified. Awaiting Apps coordinator review.
- 2026-12-24T12:23Z I checked the patch and signed 24e6d0744 for the combined branch. Strict type checking and 107 focused local checks passed, with 28 skips. My arm64 replay matched all 15 visits and closed all originals.
  - The injected store still needs a bound on queued writes. T1439 measures it before integration. Files uses no persistent store on this branch.
- 2026-12-24T12:24Z blocked: 24e6d0744 verified. Waiting for the T1439 write bound and both Linux builds with T1435.
- 2026-12-24T12:38Z unblocked
- 2026-12-24T12:38Z blocked: T1435 is checking the five reviewed changes together in 51586620078 at 080c3257c. Awaiting both Linux results and comparison on main.
- 2026-12-24T13:21Z unblocked
- 2026-12-24T13:21Z Verified 24e6d0744 in the combined change 080c3257c. Run 51586620078 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at efb00ccaa with that build. T1435 records the jobs.
- 2026-12-24T13:21Z done

## Result

An optional thumbnail source can reuse an image after Files checks the original file and the requested size. Misses still use the decoder. No persistent cache is enabled. Landed in efb00ccaa.
