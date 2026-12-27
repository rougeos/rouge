---
id: T1336
title: Files — Recheck thumbnail storage with both installed app identities
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:28Z
parent: T524
---

## Goal

The OS now provides separate cache folders for the image and trial apps (T756). Replay thumbnail reuse with the real Kit appFolders mapping, the two launcher environments in T1238 and generated app homes. Check the older T758 and T934 assumptions against the current source.

D507 puts thumbnails in the app cache. Keep retention and size open in T939. Work only in private scratch on generated inputs. No user images, installed VM, permanent cache, design or product changes.

## Done when

- [x] Compare cold and warm use, a source replacement, a missing or unusable cache, separate application identities and a deleted cache after restart. Check that nothing falls back to the database, general cache or another app’s directory.
- [x] Identify the smallest production integration that does not depend on a retention decision. Supply a repeatable test and the limits of what it covers. Keep an actual installed check separate.

## Log

- 2026-12-24T08:20Z started
- 2026-12-24T08:22Z Kit reads each app’s own cache from the current launcher environment and returns undefined for a missing, linked or mismatched folder. Files uses appFolders().data for windows and has no disk thumbnail integration. I will reuse the T934 scratch store with the current Files queue, T1238 identities and generated pixels.
- 2026-12-24T08:24Z The first 28 generated visits passed on cbe19d5e2. Both IDs decoded once, then reused only their own stored pixels. An equal-size replacement and an empty cache each required a fresh read. The real Files window databases stayed byte-for-byte unchanged across all visits and reopening.
  - Missing and mismatched folders returned no Kit cache. A write-protected folder passed Kit’s path check, but opening SQLite failed. The private adapter kept the image in memory. Adding a source change after a hit.
- 2026-12-24T08:26Z Two locked runs produced matching results across 32 visits. A replacement between a disk hit and the final check released the old picture without publishing it. The next visit read the replacement, and its next restart used those pixels. Removing a source after listing showed no picture and made no lookup. This exercises display eligibility only. Retention after a deletion stays open in T939.
- 2026-12-24T08:26Z checked: Compare cold and warm use, a source replacement, a missing or unusable cache, separate application identities and a deleted cache after restart. Check that nothing falls back to the database, general cache or another app’s directory.
- 2026-12-24T08:27Z The coordinator replay and checksums are ready under build/t1336. Use Kit’s appFolders().cache once per session and inject an optional store at visiblePictures. Look up only after opening the source and write only after readThumbnail accepts it. A failed or absent store must keep the memory path. Isolate accounting inside a thumbnail subfolder, since the T934 worker counts the containing directory. Leave persistent writes and limits open for T939.
  - Three matched runs used real Files checks and a generated pixel helper. No installed launcher, sandbox, backup or codec timing was tested. T1238 remains separate.
- 2026-12-24T08:27Z checked: Identify the smallest production integration that does not depend on a retention decision. Supply a repeatable test and the limits of what it covers. Keep an actual installed check separate.
- 2026-12-24T08:27Z blocked: Awaiting Apps review of the generated cache trial. Retention and size remain open in T939.
- 2026-12-24T08:28Z unblocked
- 2026-12-24T08:28Z I checked the source and ran the isolated trial again. All 32 results matched, with 21 decoder calls. A changed source during a hit produced no stale pixels. The next read decoded the new version and reused it on restart.
- 2026-12-24T08:28Z done

## Result

Both generated identities reused their own thumbnails and left saved windows unchanged. Unusable stores fell back to memory. Use Kit’s cache directory only, check the source first and publish a stored picture only after the normal freshness checks. No installed or retention policy change.
