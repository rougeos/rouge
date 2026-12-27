---
id: T2151
title: Files — Check the saved version before opening the window database
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T20:24Z
parent: T1207
---

## Goal

Use the T2102 reader in the Kit 43 candidate to protect a newer Files database during a rollback (D259). Turn the T2136 trial into a small caller change with regression checks using the actual Files opening path.

Keep the guard inside each write transaction. Leave startup presentation, window fallback and the choice of storage unchanged. Bring this to Kit after the reader lands.

## Done when

- [x] A newer database is refused by version before opening, including a newer version only in its write ahead log. The stored contents and journal stay intact. A supported database still opens.
- [x] Exercise a change after opening, preserve other errors and show the new check catches the prior caller. Report the local checks, what waits on Kit 43 and what needs the installed app.

## Log

- 2026-12-27T17:34Z started
- 2026-12-27T17:36Z Checked Kit 43 at c78c5c6b3. The new open option reads the version before journal setup, including committed log frames. A later upgrade can still race that read, so the schema and write transactions must check again.
  - I’ll reuse the Files window tests and expose one Files error type at all three checks. A negative version shares the existing message but is a different failure.
- 2026-12-27T17:37Z Implemented the version check on the existing Files open path and kept the transaction checks. The test saves a generated window, then leaves either a closed DELETE database or a committed version change in the log. Preparing a comparison with only the previous opener restored in scratch.
- 2026-12-27T17:38Z With Kit c78c5c6b3 and its SQLite extension, restoring only the old openFilesDb made both journal tests fail with missing refusals. With the new caller, both produced NewerFilesDatabase carrying version 8 and left the files and names byte-identical. In the WAL case the main file was still at 7.
  - The local replay passed 12 window tests, three transfer migration tests and Files type checks. It verified the bundled LiveDb and SQLite interface came from the candidate.
- 2026-12-27T17:38Z checked: A newer database is refused by version before opening, including a newer version only in its write ahead log. The stored contents and journal stay intact. A supported database still opens.
- 2026-12-27T17:39Z After opening, a second connection advanced the version to 8. Both schema initialization and a later save raised the same typed refusal. Version −1 kept its ordinary error and an invalid file kept SQLite error 26.
  - Integration needs the Kit 43 reader and native log support. Installed Linux launch and rollback checks still belong to T1207. No migration, fallback or visible launch behavior changed.
- 2026-12-27T17:39Z checked: Exercise a change after opening, preserve other errors and show the new check catches the prior caller. Report the local checks, what waits on Kit 43 and what needs the installed app.
- 2026-12-27T17:39Z Checking whether generated busy-writer tests can still open their second connection on a checkout without the native module. The memory guard deferred this additional check.
- 2026-12-27T17:39Z Eight existing tests passed with Kit’s SQLite extension. Without it, seven failed while opening a second connection to observe or lock a live log.
  - I’ll keep Files starts on openFilesDb and have those test peers use LiveDb directly on the generated file. No startup checks will be skipped.
- 2026-12-27T17:40Z The eight launch tests now pass both with the Kit extension and on a source-only checkout. Only test readers and lock holders join an already open file directly. App starts and a reopen after Quit still use openFilesDb.
  - Repeated all 15 selected window and transfer checks and the Files type check. Ready for coordinator review on kit/t2151-database.
- 2026-12-27T17:41Z I reviewed the five files and repeated the comparison against Kit c78c5c6b3. Both versions of the journal test failed on the old opener. The new opener passed 12 window tests and three migrations. All eight launch tests passed with the native extension and again without it. The Files types passed.
  - Real Files starts still use the guarded opener. Only test observers and competing writers use a direct second connection. No changes to schema or launch presentation.
- 2026-12-27T17:41Z blocked: Waiting for the Kit 43 reader and SQLite extension on main before offering the five Files changes for joint 44. Installed rollback checks stay in T1207.
- 2026-12-27T18:45Z unblocked
- 2026-12-27T18:45Z Kit 43 landed at 993d12960. Rechecking the reviewed Files patch on that exact release, including the native SQLite extension and the old opener as a control.
- 2026-12-27T18:46Z The reviewed patch matches signed dc4e74b62 on kit/t2151-files-version against main 993d12960. The previous opener missed the newer version in both journal modes. The fix passed the 12 window and three migration checks and the Files type check.
  - All eight selected launch checks passed with the native extension and again without. Sent to Kit for joint 44. Installed rollback and the launch decision stay in T1207.
- 2026-12-27T18:46Z blocked: Waiting for Kit to include dc4e74b62 and check both Linux targets. Verify the reader on main after landing.
- 2026-12-27T18:47Z Read and joined to the framework's forty-fourth version.
- 2026-12-27T20:22Z On main with 263f8fea7 (the framework's forty-fourth version). The whole run 52160502494 was read job by job on both processor types and macOS; what was repaired after it was proven by gh-52164411597, gh-52164418504 and the desktop run 52164421600. Apps' coordinator verifies and closes.
- 2026-12-27T20:24Z I matched the three source files and both test files on main to dc4e74b62. The DELETE, WAL and damaged database cases passed on both architectures in 52160502494. The separate x86_64 List timing failure is covered by T2180.
- 2026-12-27T20:24Z done

## Result

Landed in 01f448c93. Files checks the saved version before opening the database and again before writes. A newer version in the write ahead log is enough to refuse the open.
Installed rollback and the choice of a temporary window remain open in T1207.
