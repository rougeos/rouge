---
id: T1398
title: Settings — Follow the largest files from measurement to a fresh visit
status: done
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:43Z
parent: T1129
---

## Goal

T803 leaves the large file list to an ordinary program in the account. T1303 measured receiving the first three names. T1040 needs the exact entry when someone reveals it in Files.

Use a private, generated folder to try producing that first answer and checking a selection again on a later visit. Find what the existing Files and Settings code can share. Leave the choice of where this runs open.

## Done when

- [x] Measure time, file reads and memory for a normal and a large folder. Compare the first three with the full result. Check sparse files, hard links, duplicate display names, and an entry that changes or moves.
- [x] Show what can still be revealed by its exact name and identity. Check cancellation and what an incomplete measurement can claim. Record the smallest missing contract, without proposing a new permission or changing the window.

## Log

- 2026-12-24T10:35Z started
- 2026-12-24T10:37Z Files lists exact names and kinds. Kit identifies entries, but neither supplies allocated bytes. Three proven winners still need size evidence for every eligible name.
  - Measuring the metadata pass separately from retaining and sorting rows. Checking the gap between measurement and proof, plus a later visit with the original parent and item.
- 2026-12-24T10:39Z On generated Btrfs folders with 256 and 20,000 regular names, both methods found the same three. Neither read file contents. Each asked for metadata on every eligible name.
  - The first large run retained about 0.4 MiB of JS heap for three and 16 MiB for the full list with entry proofs. Metadata and identity reads took 228 of the 278 ms for three. The 96 MiB sparse file held 8 KiB.
- 2026-12-24T10:40Z checked: Measure time, file reads and memory for a normal and a large folder. Compare the first three with the full result. Check sparse files, hard links, duplicate display names, and an entry that changes or moves.
- 2026-12-24T10:40Z A same-size swap between the size read and a late identity lookup led to the replacement passing Files verification. Using the original identity on both sides of the read withheld the changed row. A file growing in place changed the largest result on a fresh pass without changing its directory stamp or identity.
  - On a fresh Files listing the original byte names confirmed, including the two names of one hard link. A move, deletion, different parent with a link to the original, alias, directory link and canceled read all withheld selection. The trial skipped the separate mount at its boundary.
- 2026-12-24T10:42Z Two final Linux arm64 replays matched the first three rows and their original entry proofs against the full readings. For 20,000 names the bounded pass took 122–125 ms and kept under 0.5 MiB of JS heap. Full rows and proofs took 157–164 ms and kept about 16 MiB. The warm generated fixture used a memory-backed disk.
  - An interrupted pass with zero, three or four proven entries produced the same Settings rows as a complete pass over just those entries. Keep coverage, age and whether more rows are known separately. A canceled measurement published nothing.
  - Files can recheck a fresh selection in the app. The missing piece is a handoff tied to the active reading and exact parent, name and item. A display label or a proof first captured at visit time is insufficient. A later size check is separate. No changes to product behavior.
- 2026-12-24T10:42Z checked: Show what can still be revealed by its exact name and identity. Check cancellation and what an incomplete measurement can claim. Record the smallest missing contract, without proposing a new permission or changing the window.
- 2026-12-24T10:42Z blocked: Waiting for Apps coordinator review of the bounded Btrfs replay and its limits.
- 2026-12-24T10:43Z On my repeat, 20,000 entries needed 20,000 size reads with either method. Keeping three rows took 145–150 ms and 471–472 KiB of retained JS heap. The full list with proofs took 212–218 ms and 16,735 KiB.
  - The same-size swap, different parent and missing proof each withheld selection. Kit and OS have the results for T1041. T1402 checks the press and the reply in Settings.
- 2026-12-24T10:43Z done

## Result

The three leading names and identities matched the full list on generated Linux folders. Keeping three reduced memory and still required checking each file. An edit in place can change the order without changing identity.

A measured row can supply the exact bytes and both identities for Show in Files. The handoff and actual window remain separate.
