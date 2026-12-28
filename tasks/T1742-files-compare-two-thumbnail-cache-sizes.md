---
id: T1742
title: Files — Compare two thumbnail cache sizes across views
status: done
owner: Files thumbnail agent
area: apps
created: 2026-12-26
updated: 2026-12-27T13:46Z
parent: T1735
---

## Goal

Choose a useful starting size for the cache in T1735. Replay the same generated visit at 32 MiB and approximately 100 MB, including the database overhead. Keep the owner’s least recently used rule from T939.

Separate the measurements from a decision about the default. Compare List, Large Icons and Columns at the same scale and in the same order.

## Choice

How much space should Files be allowed to use for thumbnails in each account?

I recommend up to 100 MB. The cache grows as you browse. A folder of 480 pictures used 1.6 MB in List. Adding Large Icons and 60 previews in Columns brought it to 78 MB. With 100 MB available, Files reused every picture on the return visit. With 32 MiB, it had to rebuild 950 of 1,020 thumbnails.

These were generated examples. Even 100 MB fills up on a longer visit. Either way Files drops the least recently used pictures first and rechecks the original before showing one.

1. Up to 100 MB per account
2. Up to 32 MiB per account

Lean: 1

## Answer

- 2026-12-27T13:39Z option 1: Up to 100 MB per account; How will this interact with snapshots/backups?

## Thread

- 2026-12-27T13:42Z agent: The 100 MB is one shared limit per account across all views. Files uses space as needed. History snapshots leave the thumbnail cache out, so keeping more snapshots won’t multiply that cost. The OS test restored an empty cache folder (T756).
  - The backup design uses the same exclusion. Originals still follow your usual history and backup settings. After a restore, Files rebuilds pictures as you browse. If you roll back just one file, Files checks the original again before showing any saved thumbnail.
  - The snapshot behavior has been tested. The full backup and restore path with Files still needs an installed check.

## Done when

- [x] Report the actual disk cost and how many pictures need decoding again after switching views and reopening. Explain any differences from the private List trial and how the images were produced.
- [x] Put the measured tradeoff and recommendation in the owner’s inbox. Record the chosen budget with the storage rules in the Files spec.

## Log

- 2026-12-26T17:46Z started
- 2026-12-26T17:47Z The six generated source patterns in T1433 give 18 measured output sizes. I will replay their order with same-length RGBA records and the T1735 worker, one temporary database at a time. This isolates eviction and database overhead from decoding and pending saves.
- 2026-12-26T17:48Z With normal pressure and one bounded memory-backed filesystem, the real worker kept only 306 of 480 large icons and no List entries at 32 MiB. The larger cache kept both full sets and 60 Columns previews in 78.37 MB. After 240 previews even that budget lost all List entries. The run used generated pixels matching all 18 recorded dimensions. It measured cache reads, writes and reopenings, without launching a decoder.
- 2026-12-26T17:49Z checked: Report the actual disk cost and how many pictures need decoding again after switching views and reopening. Explain any differences from the private List trial and how the images were produced.
- 2026-12-26T17:49Z I recalculated the return visits from the private worker logs. In List alone 480 generated pictures occupied 1.59 MB. After seeing the same folder in Large Icons and opening 60 Columns previews, 32 MiB missed 950 of 1,020 return visits. The 100 MB limit kept every one in 78.37 MB.
  - After 240 Columns previews the larger cache still missed 1,074 of 1,200 on the full return. Returning to Columns alone retained all 240. The trial used the same image dimensions as T1433 and waited for each save. It measures capacity, not browsing time.
- 2026-12-26T17:49Z Returning through List, Large Icons and 60 selected Columns previews needed 950 of 1,020 decodes again at 32 MiB versus none at 100 MB. With 240 previews the return still missed 1,074 of 1,200 at the larger limit, compared with 1,200 at 32 MiB. A direct return to just those 240 missed zero versus 157.
  - I recommend the larger ceiling if all three raw sizes share this store. List alone took only 1.59 MB. The coordinator has the replay and the budget remains open.
- 2026-12-26T17:49Z asked: How much space should Files be allowed to use for thumbnails in each account? I recommend up to 100 MB. The cache grows as you browse. A folder of 480 pictures used 1.6 MB in List. Adding Large Icons and 60 previews in Columns brought it to 78 MB. With 100 MB available, Files reused every picture on the return visit. With 32 MiB, it had to rebuild 950 of 1,020 thumbnails. These were generated examples. Even 100 MB fills up on a longer visit. Either way Files drops the least recently used pictures first and rechecks the original before showing one. (1: Up to 100 MB per account; 2: Up to 32 MiB per account)
- 2026-12-27T13:39Z answered: option 1 (Up to 100 MB per account); How will this interact with snapshots/backups?
- 2026-12-27T13:40Z The owner chose up to 100 MB per account. Checking which folder holds the database, whether history and backups include it, and what restoring an account does to the cache.
- 2026-12-27T13:45Z checked: Put the measured tradeoff and recommendation in the owner’s inbox. Record the chosen budget with the storage rules in the Files spec.
- 2026-12-27T13:45Z D558 records 100,000,000 bytes per account across all views. I checked the trial totals of 78,372,864 bytes after 60 previews and 99,999,744 at peak after 240. The OS snapshot test in T756 restored an empty cache. The backup specification excludes it too. The installed end-to-end backup check is outstanding.
- 2026-12-27T13:46Z done

## Result

D558 landed in c95e2c767. All three views share up to 100 MB per account including the database. History and backups exclude the thumbnail cache. Files checks the original and can regenerate the pictures after restore.

T2076 checks the reader against disk replacement. The full backup and restore path still needs an installed check.
