---
id: T1833
title: Files — Retire visits to app data when the app changes
status: done
owner: Files actions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:10Z
parent: T771
---

## Goal

T1829 found that a visit in Forward can return to a generated app folder after the app was removed and reinstalled. Prepare the smallest private correction for the next T771 iteration. Keep the registered preview and main unchanged.

Use the existing generated app record for this sample only. Keep the warning, the two removal choices and ordinary folder history. A stored path or app ID cannot confirm a new record.

## Done when

- [x] Trace the old and proposed history across Back, removal with data kept, reinstall under the same ID, reset and deletion. Include nested visits and an unrelated app that must retain its history.
- [x] Give the coordinator a short review patch against b731d06e7 and identify where installation or retained-data evidence would be required for a real app. Leave visual review and behavioral verification with T771.

## Log

- 2026-12-26T23:03Z started
- 2026-12-26T23:05Z The sample replaces just the affected row on keep, reinstall, reset or a failed deletion. Successful deletion drops it. Back and Forward currently retain only paths, selections and searches.
  - I will bind the open folder and its history to the exact generated row from Show App Data, keeping other apps and ordinary folders independent.
- 2026-12-26T23:06Z The single-file draft now binds the confirmed row into nested visits and both history stacks. A changed active folder withholds its rows and returns to Apps.
  - The base archive lacks the preview’s Table.isAbsent. For the private scoped types I restored the exact T772 parent delta recorded in T771. Memory pressure is above normal, so the check waited while I traced the code.
- 2026-12-26T23:07Z Source trace recorded in build/t1833/README.md. Forward may restore Notes and its Data child only while the same generated record survives. Keep, reinstall, reset, deletion and the retained Mail failure all retire prior visits. Music and Downloads retain their own visits.
  - The scoped type check passed at normal pressure with only the documented T772 Table delta. The review patch applied byte-for-byte to a fresh archive.
- 2026-12-26T23:07Z checked: Trace the old and proposed history across Back, removal with data kept, reinstall under the same ID, reset and deletion. Include nested visits and an unrelated app that must retain its history.
- 2026-12-26T23:07Z Private review.patch touches files.tsx only at b731d06e7. Actual Files needs current T770 and T1331 installation or retained-data evidence at confirmation and on each return. The preview, wording and layout are unchanged. No visual or behavioral checks ran.
- 2026-12-26T23:07Z checked: Give the coordinator a short review patch against b731d06e7 and identify where installation or retained-data evidence would be required for a real app. Leave visual review and behavioral verification with T771.
- 2026-12-26T23:10Z I applied the draft separately to b731d06e7 and compared it byte for byte with the proposed file. The scoped types passed with the existing T772 table change. I checked how the generated records change on removal, reinstall, reset and the Mail failure.
  - The draft carries the confirmed record through nested visits and filters both history stacks. T771 keeps review of the proposed behavior. The current preview has not changed.
- 2026-12-26T23:10Z done

## Result

Source review and private proposal complete. Behavioral checks and preview changes remain with T771.
