---
id: T1392
title: Settings — Keep app sizes independent of the disk reading
status: done
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:30Z
parent: T1129
---

## Goal

OS T803 reports the disk separately from a later app list and sizes. T1097 found that a late list could mislabel data as retained after reinstall. Check the two readings together with T1384 and the current Settings app calculation.

Find what a person can still learn when one report is missing or older than the other. Keep this comparison private, without changing the screen or deciding the service format.

## Done when

- [x] Compare a complete app measurement with older and newer disk readings, a change of role, disappearance of either report, a partial list, an update, removal and reinstall. Include app data larger than the disk reading’s used amount.
- [x] Give a minimal example and recommend the calculation boundary. Identify which fields need the same reading and what the app service or Kit must provide.

## Log

- 2026-12-24T10:27Z started
- 2026-12-24T10:27Z The existing storageReport needs disk capacity before calling its app calculation. It also checks private usage against disk-derived account usage. I will compare that join with the same app calculation using only the independent app answer.
  - Using the signed T1384 revision fdcc5eabe and the current Kit List decoder, with generated measurements and deliveries.
- 2026-12-24T10:29Z Under the Apps lock the first replay passed 24 unchanged storage tests and six private comparisons. With 20 bytes used in the disk report, 25 bytes of app data disappeared from both the total and the app row in the joined calculation. With no disk capacity even the independent program estimate disappeared.
  - Calling the same app calculation with its own 25-byte bound kept the measured data and the 50-byte program estimate. The disk amount stayed unchanged. All 70 orders of the generated replacements matched independent results.
- 2026-12-24T10:29Z checked: Compare a complete app measurement with older and newer disk readings, a change of role, disappearance of either report, a partial list, an update, removal and reinstall. Include app data larger than the disk reading’s used amount.
- 2026-12-24T10:30Z I repeated all 31 checks and compared the generated records with the second run. Sent the independent-reading example to OS for T803. T1395 covers the application calculation.
- 2026-12-24T10:30Z Both final runs passed 31 checks and agreed on 18 generated records. Current List distinguishes a reinstall and identifies other branches. Two identical decoded Lists still fit account estimates of 65 or 105 bytes and image estimates of 90 or 80.
  - Use one current app answer for both program lists and their coverage, starts, sizes, shared runtimes, private detail and any cache estimate. Only two complete lists can establish absence. A fresh disk amount cannot detect a stale app list.
  - Use diskUsage separately. Preserve the independent app figures and their coverage through disk changes. Replay with bash build/t1392/replay. This is a private calculation comparison without any live measurement.
- 2026-12-24T10:30Z checked: Give a minimal example and recommend the calculation boundary. Identify which fields need the same reading and what the app service or Kit must provide.
- 2026-12-24T10:30Z blocked: Awaiting Apps review and the later T803 app measurement. No change to the disk reader, service or preview.
- 2026-12-24T10:30Z done

## Result

An older disk value could hide 25 bytes of current app data. Replayed 70 delivery orders and 18 records. Keep the two readings separate. OS has the example and T1395 covers the calculation.
