---
id: T927
title: Files — Measure copying several selected files into one folder
status: done
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:08Z
parent: T797
---

## Goal

T848 checks one file against both displayed folders before Files queues it. When copying several selections from that same listing, a fast first copy can change the destination before the remaining requests are admitted.

Measure that risk using the current FolderCache and queue in isolation. Preserve one job per file and the original source and destination checks. Keep the two active transfer slots and never overwrite existing files.

This covers regular files within the existing Home scope. Keep the progress design, crash recovery policy and cross-volume moves separate.

## Done when

- [x] Exercise 1, 16 and 256 selected regular files from one generated listing with a fast recipient and with a held first pair. Record admitted, completed and stale counts, requests, slot use and timing. Distinguish test doubles from real filesystem work.
- [x] Identify where the displayed selection can be lost or delayed. Try one shared identity lookup for the selection in isolation if useful. Check replacements, conflicts, cancellation before submission and a destination changed by another writer. Report the smallest follow-up that preserves the original identity checks.

## Log

- 2026-12-23T17:04Z started
- 2026-12-23T17:04Z Starting from 829a6291c. The single-item handoff rechecks both displayed folder stamps before each enqueue. The producer may already change the destination before the next handoff.
  - Reusing the T848 fixture approach with a generated Home and a controlled Kit host. Compare serial, concurrent and shared proofs under the two-slot queue.
- 2026-12-23T17:06Z Pilot on Linux arm64 confirmed a race. Serial admission copied 1 of 256 fast files and rejected 255 as stale. Holding the first pair until all checks returned allowed 256.
  - Starting all checks together passed with immediate lookups but admitted only two with a delayed tail. One shared source lookup and one target lookup admitted 256 while keeping the existing two-worker queue.
  - Repeating the matrix with alternating ordering and fault checks.
- 2026-12-23T17:06Z checked: Exercise 1, 16 and 256 selected regular files from one generated listing with a fast recipient and with a held first pair. Record admitted, completed and stale counts, requests, slot use and timing. Distinguish test doubles from real filesystem work.
- 2026-12-23T17:06Z Eleven readings per condition after one warmup. With 256 files and fast writes, serial submitted 1, eight concurrent checks submitted 8, all together submitted 256 or only 2 with delayed replies.
  - When producers waited, all 256 were admitted. Median admission took 108.25 ms serial, 21.32 ms all together, 1.02 ms sharing proofs. The last used four directory pins and two identity requests.
  - A change to either parent, a replacement, an unrelated destination write, cancellation or an unavailable identity before submission started no jobs in the shared trial.
- 2026-12-23T17:07Z Recommend validating all displayed rows and the two unchanged listings together, then submitting one job per item with its own original binding and the existing dispatch checks. Keep two active slots.
  - After admission, a replacement, conflict or queued cancellation left 15 copies and one corresponding refusal or cancellation. Switching either parent left 2 pinned copies and 14 ESTALE, with nothing written into the replacement folder.
  - Scheduling once reduced notifications from 512 to 257. With a full snapshot read per update, median admission fell from 8.53 to 1.23 ms. No clear gain with a counting listener.
  - The local report and replay materials are under build/t927. The trial used controlled identities and exclusive writes on tmpfs, without native copy, UI, CI or production changes.
- 2026-12-23T17:07Z checked: Identify where the displayed selection can be lost or delayed. Try one shared identity lookup for the selection in isolation if useful. Check replacements, conflicts, cancellation before submission and a destination changed by another writer. Report the smallest follow-up that preserves the original identity checks.
- 2026-12-23T17:08Z done

## Result

Reviewed the generated copy trial. With 256 fast writes only one serial request was admitted. Starting them together still lost 254 with delayed replies. Checking all names before the first write admitted the whole selection and retained two active slots. The native producer still needs verification.
