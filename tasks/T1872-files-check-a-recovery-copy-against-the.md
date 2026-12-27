---
id: T1872
title: Files — Check a recovery copy against the app’s current status after open
status: done
owner: Files recovery agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:42Z
parent: T1155
---

## Goal

Kit T1865 proposes a fresh service reading after opening the file. OS T770 confirms that a removed app can keep the same identifier as the prior installation. A built-in app can have no installation identifier at all. Check what Files needs to compare before it lets the open file go to a copy.

Use the existing queue and producer trials with recording operations. Keep this a private comparison. Do not implement another service or decide an interface that belongs to OS or Kit.

## Done when

- [x] Show what happens at removal with data kept, a newly confirmed visit to kept data, reinstallation, a built-in app reset and an unavailable reading. Include changes while the source is opening and while the fresh reading is pending. Distinguish an earlier call or Watch from the fresh reply.
- [x] Preserve the original open file through dispatch and a later removal. Check Stop and closure of every held file on refusal, conflict and failure. Report the minimum information Files still needs from T770, T1331 or T1865, with a bounded replay.

## Log

- 2026-12-27T00:35Z started
- 2026-12-27T00:36Z T1865 can establish the order of opening and checking. A fresh answer still needs to distinguish installed from kept even with identical file, parent and installation identities.
  - I will compare both orders of a change during the read. For an app of the image I will keep the confirmed data folder open while checking its current name, including a reset that leaves the nested parent and file unchanged.
- 2026-12-27T00:38Z The recording trial reproduced four incorrect admissions. Checking only the installation ID, taking an earlier reply or reusing Watch let an old confirmation copy after removal with data kept. Comparing an open folder with itself missed a built-in reset.
  - A fresh post-open reading of status and installation evidence rejected the first case. Checking the folder now at the app name against the held data folder rejected the reset. A new confirmation of kept data worked.
- 2026-12-27T00:38Z checked: Show what happens at removal with data kept, a newly confirmed visit to kept data, reinstallation, a built-in app reset and an unavailable reading. Include changes while the source is opening and while the fresh reading is pending. Distinguish an earlier call or Watch from the fresh reply.
- 2026-12-27T00:39Z The final two recordings agreed on 39 schedules including five controls. A changed status before the fresh sample refused delivery. A matching sample taken after opening could arrive after removal and still attest to that open file.
  - Keeping a duplicate let the original finish through removal, reinstall or reset. Looking up its name again instead lost it. Stop before publication prevented the copy and a late Stop preserved it. Both collisions left the existing item alone.
  - All 92 folder handles, 38 opened files and 17 worker duplicates were released once. These are generated records with real Files queue and producer and Kit JavaScript. T770 and T1331 must still supply current facts. T1865 must verify duplication and exclusive copy on the actual open file.
- 2026-12-27T00:39Z checked: Preserve the original open file through dispatch and a later removal. Check Stop and closure of every held file on refusal, conflict and failure. Report the minimum information Files still needs from T770, T1331 or T1865, with a bounded replay.
- 2026-12-27T00:42Z I verified the private checksums and matched the full replay at eb5974f6a. All 39 cases agreed. All 147 generated handles closed once. A fresh reading after opening distinguished a kept app from the installation that had been confirmed, even when the identifier stayed the same.
- 2026-12-27T00:42Z done

## Result

An earlier answer, Watch, the installation ID alone and a stale folder compared with itself each let an obsolete copy through. A new confirmation for kept data worked. The copy kept its original handle across removal and Stop respected a published result.
The service and native handoff remain simulated pending T770, T1331 and T1865.
