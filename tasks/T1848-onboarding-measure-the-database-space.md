---
id: T1848
title: Onboarding — Measure the database space for setup progress
status: done
owner: Onboarding progress agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:45Z
parent: T497
---

## Goal

The first setup has a 1 MiB progress directory (OS T1757). T1845 measured a standalone record. Check how much room the framework database needs for the same generated choices before anyone relies on it to restore work across restarts (D501).

Measure the whole directory, including the journal, shared memory and any lock. Keep account inputs and computer settings out of the trial. Leave the choice of a storage format open.

## Done when

- [x] Compare opening the database, the first review, repeated edits and a restart. Measure both the highest observed usage while open and what remains after closing. Include a reader held across writes if the framework allows it.
- [x] Use the shipped framework interfaces where available. Distinguish any stand-in from the framework, compare with the OS allowance and supply a replay and limits. Do not change the installed system or app.

## Log

- 2026-12-26T23:41Z started
- 2026-12-26T23:42Z Kit opens its default file database in WAL mode. On Node it keeps the log index in memory and permits a second connection in the same process. I will measure every commit with the default unchanged, then repeat while the second connection holds a read transaction.
- 2026-12-26T23:43Z Two repeated Kit LiveDb runs matched, with and without a second connection holding a read transaction.
  - The first review took 16,488 bytes. Each committed change added 4,120 bytes.\nAt edit 250 the files occupied 1,048,576 allocated bytes.
  - At edit 251 both runs crossed 1 MiB and stopped, at 1,050,608 bytes of content and 1,052,672 allocated.\nClosing the last connection left 8,192 bytes.
  - Each fresh process recovered the exact draft, including after a five-edit control.
- 2026-12-26T23:43Z checked: Compare opening the database, the first review, repeated edits and a restart. Measure both the highest observed usage while open and what remains after closing. Include a reader held across writes if the framework allows it.
- 2026-12-26T23:43Z Replay and measurements are ready for review under build/t1848.
  - The real default Kit LiveDb and SQLite held one generated progress row. The schema and one commit per edit are trial inputs. No system setting changed.
  - Only the database and WAL appeared. Both runs passed the allowance before the automatic checkpoint. The trial measured local file sizes without enforcing a Linux quota or simulating a power cut.
- 2026-12-26T23:43Z checked: Use the shipped framework interfaces where available. Distinguish any stand-in from the framework, compare with the OS allowance and supply a replay and limits. Do not change the installed system or app.
- 2026-12-26T23:45Z I read both scripts and replayed all three trials. Every recorded measurement matched and all three new readers recovered the saved draft. I shared the size while open and after closing with Kit and OS. The workload assumes a separate commit for every edit.
- 2026-12-26T23:45Z done

## Result

With a commit per edit, the default database crossed the 1 MiB allowance on edit 251. The write-ahead log grew by 4,120 bytes per edit. A second connection holding a read transaction made no difference up to that point.

All three restarts recovered the exact draft. Closing the last connection left 8 KiB. This trial measured files on the Mac. It did not enforce a quota or simulate a power cut.
