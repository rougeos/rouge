---
id: T740
title: Files — Measure the cost and limits of checking a restored selection
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:05Z
parent: T739
---

## Goal

Use generated folders to compare matching a selection by name, by name and kind, and by the identity already available from the filesystem. Give T739 evidence about the difference between replacing a document and saving it in place.

Keep this in a disposable trial. Do not choose persistence or retention rules, change the database or read personal files.

## Done when

- [x] Check a same-path replacement, an in-place edit, saving through rename, a different kind, a missing item, and a temporarily unavailable folder. State what the identifiers can and cannot distinguish.
- [x] Compare the extra work of remembering and checking one, one hundred and 12,000 selected entries. Count directory reads and metadata queries and report timing and uncertainty. Avoid touching unrelated entries.
- [x] Report the measured trade-offs to the coordinator in T739. Leave production behavior unchanged.

## Log

- 2026-12-23T11:02Z started
- 2026-12-23T11:02Z Using generated fixtures only. Compare exact names, cached kinds, and extra parent and selected-entry metadata queries in separate save and restore passes. Keep the same 12,000 selected maximum with unrelated controls, measuring the extra work beyond reading and indexing the listing. Include an in-place edit and a logical save by replacing the file.
- 2026-12-23T11:03Z The generated macOS cases retained an in-place edit by all three checks. Replacing a file with an unrelated file and saving an edited document by renaming its temporary file gave identical answers. Name and kind both accepted it, while device and inode changed. Name alone also accepted a directory in its place.
  - A new parent containing a hard link to the original passed the file-object check, while comparing both parent and item rejected it. Missing or offline had no match. Restoring the original parent and file matched again. Content and change times changed on an ordinary edit. These identifiers describe one observation, without proving permanent identity or logical document continuity.
  - The arm64 timing trial entered the shared queue at 11:02:48 UTC with a 560s limit including queue delay.
- 2026-12-23T11:03Z checked: Check a same-path replacement, an in-place edit, saving through rename, a different kind, a missing item, and a temporarily unavailable folder. State what the identifiers can and cannot distinguish.
- 2026-12-23T11:04Z Linux arm64 repeated all nine cases. About 40s in the shared queue and 3s to run. Seven paired rounds after one warm-up on tmpfs. Each phase read the 12,128 entries once with FolderCache, then made a common name index. Listing medians were 7.33 ms save and 7.27 ms restore, plus 2.17 and 1.71 ms indexing. The following medians exclude those shared costs.
  - Name / name and cached kind / parent and file evidence, in ms for save then restore.
  - 1 selected — 0.004 / 0.007 / 0.50 then 0.005 / 0.005 / 0.48.
  - 100 selected — 0.005 / 0.052 / 1.64 then 0.040 / 0.029 / 1.32.
  - 12,000 selected — 0.014 / 0.87 / 128.33 then 1.15 / 1.08 / 126.80.
  - No extra directory reads. The first two used no extra metadata. The last opened Home and Work, checked the parent once, and issued one no-follow query per selected name per phase, up to eight in flight. None on the 128 other entries.
  - The last method ranged from 0.24–2.62, 1.13–5.43 and 115.66–152.07 ms to save, 0.22–1.13, 1.10–2.29 and 120.38–161.53 ms to restore. Includes scheduling noise in a shared VM. Excludes SQLite, encoding, UI and cold or network storage. It measures object evidence at two instants. Inodes can be reused and a mount can change.
- 2026-12-23T11:04Z checked: Compare the extra work of remembering and checking one, one hundred and 12,000 selected entries. Count directory reads and metadata queries and report timing and uncertainty. Avoid touching unrelated entries.
- 2026-12-23T11:05Z Sent the trade-offs for T739 to the coordinator in #5060. Saved the raw Linux and Mac results, reproduction steps and summary in the isolated trial. No changes to production, stored data or the owner decision.
- 2026-12-23T11:05Z checked: Report the measured trade-offs to the coordinator in T739. Leave production behavior unchanged.
- 2026-12-23T11:05Z done

## Result

Checked the seven rounds on arm64 Linux. Matching name and kind adds no filesystem calls. Checking the parent and selected objects scales with the number selected and cannot tell a save by replacement from an unrelated file taking its place. The results are in T739. No persistence policy changed.
