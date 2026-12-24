---
id: T1097
title: Settings — Follow app storage through removal and reinstall
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:07Z
parent: T802
---

## Goal

Settings should explain which app owns space after the program is removed and its data kept. The program list and the storage measurement may finish at different times. Try a reinstall with the same app ID while a previous reading is still on its way.

Use the T831 reader and generated app service answers from the Files trials. Keep the test read-only. Leave the removal action, owner decisions and the actual accounting service separate.

## Done when

- [x] Compare the report before and after keeping data, a reinstall and removal of a second branch. Include one partial answer. Check active, retained, unmatched, cache and program sizes without counting the same bytes twice.
- [x] Delay one part of a reading and compare what Files and Settings can conclude. If an outcome is ambiguous, show the smallest pair of histories and what the UI or OS provider would need to keep its answer honest. Keep any platform follow-up with T803.

## Log

- 2026-12-23T23:05Z started
- 2026-12-23T23:05Z Settings accepts a single reading. Its completeness flags cover each program location, but they do not say whether both lists and the app bytes were measured together. Comparing consistent and deliberately mixed readings from generated T1060 examples.
- 2026-12-23T23:06Z Fourteen existing storage checks and two generated tests passed. The 25 private bytes moved from active to retained and back. Removing a 50-byte second program left private bytes and cache unchanged, and Files still saw identical List and Access answers. With partial coverage, 25 private and 15 unmatched became 40 unmatched with retained, cache savings and the incomplete program estimate unknown.
- 2026-12-23T23:06Z checked: Compare the report before and after keeping data, a reinstall and removal of a second branch. Include one partial answer. Check active, retained, unmatched, cache and program sizes without counting the same bytes twice.
- 2026-12-23T23:07Z Two replays passed 17 checks each with identical generated records. Staying removed and reinstalling after enumeration produced identical delayed Files answers and Settings inputs at zero reclaimable cache. Fresh Files evidence saw the reinstall but still could not detect removal of a nonstarting branch.
  - A stale starting row marked partial still said active. Withholding the obsolete list gave 25 unmatched and unknown retained, program estimate and savings. Rejecting superseded requests alone did not prevent mixing parts inside one request.
  - For T803, request a consistent reading or common revision and invalidation across both program lists, starting copies, private bytes and savings. This is an integration risk in a controlled comparison, with no live service or change to the calculation.
- 2026-12-23T23:07Z checked: Delay one part of a reading and compare what Files and Settings can conclude. If an outcome is ambiguous, show the smallest pair of histories and what the UI or OS provider would need to keep its answer honest. Keep any platform follow-up with T803.
- 2026-12-23T23:07Z blocked: Awaiting Apps review and any T803 coordination.
- 2026-12-23T23:07Z done

## Result

Replayed all 17 checks and matched 21 records exactly. One private data total followed an app through removal, reinstall and a second branch. Program estimates stayed separate.

A stale inventory can still mislabel those bytes. A fresh Files listing cannot establish all the installed versions. Sent the two cases to T803 for a consistent reading. The existing arithmetic needs no change. The service and installed screen remain open.
