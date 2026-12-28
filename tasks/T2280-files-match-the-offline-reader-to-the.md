---
id: T2280
title: Files — Match the offline reader to the installed desktop 45 revision
status: done
owner: apps-cache-scope
area: apps
created: 2026-12-28
updated: 2026-12-28T02:14Z
parent: T1735
---

## Goal

OS checked the archive before the visit. The image records 95865a3afe03 instead of 18110657f125. Confirm the reader inputs, update the desktop 45 revision and prepare a replacement for the disposable test account. Preserve the desktop 42 reference and the List exercise.

## Done when

- [x] Check both source revisions and compare the original and replacement archives file by file. Keep the revision check strict.
- [x] Rehearse with generated data and give OS the corrected archive and checksum. Leave the installed trial to OS.

## Log

- 2026-12-28T02:12Z started: Checking archive members and the two desktop 45 revisions before preparing the corrected private pack.
- 2026-12-28T02:13Z Files and Kit both pin 95865a3afe03. The two revisions differ only in Markdown.
  - Prepared a separate archive changing just the two complete desktop 45 hashes. The original archive, desktop 42 reader and List script remain unchanged. Local memory pressure is elevated, so the generated rehearsal is deferred.
- 2026-12-28T02:13Z checked: Check both source revisions and compare the original and replacement archives file by file. Keep the revision check strict.
- 2026-12-28T02:13Z I checked the replacement against the original checksum, then compared every member including its metadata. Exactly two strings changed. The Files and Kit build definitions both use the corrected revision. Sent the replacement and its checksum to OS.
- 2026-12-28T02:14Z Pressure returned to normal. The guarded rehearsal passed 18 visits across desktop 42 and corrected 45. Nine controls refused cleanly including the former revision, abbreviated value and a one-digit change. The synthetic account cache stayed unchanged.
  - The coordinator independently reproduced the result and sent the 55,193-byte archive to OS. SHA-256 3761b42d99bc8969ddd0e42d9ae8fee6127ef2f2d8895a3f15a94b7977439a85. Installed behavior remains for OS.
- 2026-12-28T02:14Z checked: Rehearse with generated data and give OS the corrected archive and checksum. Leave the installed trial to OS.
- 2026-12-28T02:14Z done

## Result

OS has the corrected reader and checksum. Both supported revisions passed 18 visits in total using generated files. The guard rejected nine cases, including the previous desktop 45 revision. The installed check remains open in T1735.
