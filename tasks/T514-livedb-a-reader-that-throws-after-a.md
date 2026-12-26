---
id: T514
title: LiveDb: a reader that throws after a commit makes a saved write look failed
status: done
owner: t616-emoji-picker
area: kit
created: 2026-12-22
updated: 2026-12-23T19:34Z
---

## Goal

Found while fixing T509, not changed there: after a write commits, the live database tells its readers, and a reader that throws stops the others and throws to the writer. So a write that was saved looks failed to its caller, who may then write it again.

T394 removed exactly this for a refresh that fails; a reader that throws is the same case by another door. The readers today are React's, which do not throw, so no app is known to be affected.

After a rollback the readers are already told inside a guard (T509): a reader that throws is reported and the rest are still told.

## Done when

- [x] After a commit, a reader that throws does not reach the writer and does not stop the other readers from being told; it is reported once
- [x] A test: a throwing reader, a write that commits, the caller sees success and every other reader is told; the existing tests unchanged

## Log

- 2026-12-23T17:43Z started: Starts with a test that shows it; branch kit/t514-reader-throws from main.
- 2026-12-23T17:49Z Repaired on kit/t514-reader-throws, head 41b4f6681, for the coordinator to read.
  - The test came first and failed on main: a reader that throws made LiveDb.transaction throw after the write was saved, and the readers after it were not told.
  - Now each reader is told inside a guard, its error is written once to standard error, and the writer gets its value. The same for a commit by another connection, where the error came out of a timer.
  - One exception, on purpose: the errors that end a round of writes without end (React's "Maximum update depth exceeded" and the stack's overflow) still go to the writer. With them kept back, a component that writes each time it is drawn hung the app. Tested with both of React's builds.
  - Checked on the Mac: live-query 36 and 15 tests, canvas fakes 6, Tasks' controllers 5, Files' window state 27, types. Not run: a workflow.
  - Not repaired, not seen in an app: a read after the commit that cannot begin or end still throws to the writer. Shown only with a rollback journal and a lock by another connection; every database the framework opens asks for WAL, where the same lock did no harm.
- 2026-12-23T17:49Z checked: After a commit, a reader that throws does not reach the writer and does not stop the other readers from being told; it is reported once
- 2026-12-23T17:49Z checked: A test: a throwing reader, a write that commits, the caller sees success and every other reader is told; the existing tests unchanged
- 2026-12-23T17:56Z New head 3b14db8db: the exception is stated in the documentation of the functions that write, and one line in the code says why the read after a commit is left unguarded, as the coordinator asked. Comments only; 51 tests and the types pass.
- 2026-12-23T18:05Z New head ccbe1f4d7: the guard is one exported function, tellReaders(readers), on the coordinator's word, so that no app matches React's error text (Files needs it, T950). LiveDb uses the same function.
  - Its test covers a reader that throws, one that throws no error object, and the error that ends a loop. 52 live-query tests, 6 of the canvas and the types pass on the Mac; no workflow run.
- 2026-12-23T19:34Z done

## Result

On main in 2330f2f56; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).
