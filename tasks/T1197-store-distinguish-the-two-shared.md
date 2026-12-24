---
id: T1197
title: Store — Distinguish the two shared appearance files from app requests
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:14Z
parent: T508
---

## Goal

OS T1188 gives every sandboxed app read access to two GTK style files. The App Store and Settings need to distinguish this default from rights the app requested. Keep the complete report available and retain the distinction between a missing answer and a confirmed empty answer.

Check the new OS records with the proposed reader and the current Store. Include T931, which counts all grants. Leave the registered previews, the Kit reader and system permissions unchanged.

## Done when

- [x] Compare both offered and installed reports, with and without the new rows. Show how to identify just these two unconditional image grants by exact name and read level. Preserve explicit requests, other origins, conditions, broader folders, partial access and refusals.
- [x] Rehearse the T931 check with the proposed service records and confirm the permitted calls, raw counts and error handling. Report any change needed in the Store or Settings and the limits of this trial.

## Log

- 2026-12-24T03:11Z started
- 2026-12-24T03:13Z The only changes to the four recorded replies are two unconditional image grants for reading the GTK 3 and GTK 4 style files. Access and Look each rise from one to three grants. Access with an account grant rises from four to six. Refusals and asked flags on earlier rows are unchanged.
  - The public reader rejects a malformed asked field, treats an unknown origin as not-known and maps an omitted condition to an empty array. I am checking both valid and malformed combinations against the Store hook and the read-only probe.
- 2026-12-24T03:13Z The Store hook kept all granted and refused rows in ten service examples and 24 generated cases. Access and ordinary Look now give three grants and one refusal. Access with an account grant gives six and zero. The Look with unknown image coverage gives three and zero, with no requests and no positive installation answer.
  - Only the two exact read-only, unconditional image grants with asked false were grouped. A missing or nonboolean asked value and malformed conditions made the report unreadable. Unknown origin remained unknown. A missing answer remained separate from zero grants.
- 2026-12-24T03:14Z The unchanged T931-next bundle passed 32 socket cases with 31 List calls, 23 Access calls and no other calls. One service was absent. Counts include both style grants. Both runs matched byte for byte. No controller change is needed to retain the new valid rows. Group only the two matching grants in a future presentation and keep full details available.
  - The local replay and evidence are in build/t1197/README.md. No installed service, permission changes, preview or lab check.
- 2026-12-24T03:14Z checked: Compare both offered and installed reports, with and without the new rows. Show how to identify just these two unconditional image grants by exact name and read level. Preserve explicit requests, other origins, conditions, broader folders, partial access and refusals.
- 2026-12-24T03:14Z checked: Rehearse the T931 check with the proposed service records and confirm the permitted calls, raw counts and error handling. Report any change needed in the Store or Settings and the limits of this trial.
- 2026-12-24T03:14Z Replayed all 66 cases with OS 41c40bf85 and the Store hook on Kit 2fc648b76. The results matched the earlier revisions byte for byte. The newer bundle also contains an unrelated list accessibility field.
  - The probe kept the same digest. Sent the results to OS. T1142 retains the live check.
- 2026-12-24T03:14Z done

## Result

The proposed Store reader preserves the two default grants and distinguishes the app’s requests. The complete permission count includes both.

All 34 report checks and 32 private socket checks passed again with the latest OS records. T508 has the grouping rule for Store and Settings. The installed service remains with OS in T1142.
