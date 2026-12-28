---
id: T1849
title: Onboarding — Keep setup progress below the limit while editing
status: done
owner: Onboarding progress agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:49Z
parent: T497
---

## Goal

T1848 found that a small record in a default Kit database can take more than the 1 MiB setup allowance while it is open. Compare a bounded way of saving that keeps an acknowledged edit readable on restart, including when another reader still holds an older answer.

Use the same generated record, real framework database and disposable directory as T1848. Leave the platform defaults, app package and storage choice alone.

## Done when

- [x] Compare ordinary edits and a reader that holds an old value across them. Measure total disk use while open and on closing. Show whether the trial can stay within the allowance, distinguish refusal from a saved edit and retry after the reader releases.
- [x] Reopen from a new process and compare with the last acknowledged edit, including an interruption while the database is open. Include a control, a bounded replay and the limits on applying this to the installed setup.

## Log

- 2026-12-26T23:46Z started
- 2026-12-26T23:47Z The comparison is ready under build/t1849, with the same generated record and default LiveDb control as T1848.
  - I added a 32-page case and a separate refusal before writing if the WAL cannot be truncated at a trial watermark.
  - The first local check stopped before starting because memory pressure rose above normal.
- 2026-12-26T23:48Z Through Kit LiveDb the exact suggested assignment read back as 32. With one writer, 300 edits peaked at 143,360 allocated bytes.
  - With the reader holding the first review the same setting crossed 1 MiB at edit 251, matching the unmodified control.
  - At a trial threshold of 256 KiB, SQLite reported a busy checkpoint before edit 60. The trial refused it before UPDATE. After release the same edit succeeded once.
- 2026-12-26T23:49Z checked: Compare ordinary edits and a reader that holds an old value across them. Measure total disk use while open and on closing. Show whether the trial can stay within the allowance, distinguish refusal from a saved edit and retry after the reader releases.
- 2026-12-26T23:49Z All eight cases reopened in fresh processes. Three runs gave identical traces. Every clean final close left 8,192 bytes.
  - With no close, the refusal recovered edit 59. The explicit retry recovered edit 60. A writer exiting inside edit 61 also left exactly 60.
  - The generated row and serial measured process exit on macOS. Power loss, a real Linux quota and larger writes remain untested. Replay and limits are in build/t1849.
- 2026-12-26T23:49Z checked: Reopen from a new process and compare with the last acknowledged edit, including an interruption while the database is open. Include a control, a bounded replay and the limits on applying this to the installed setup.
- 2026-12-26T23:49Z I verified the manifest, read both programs and replayed all eight cases. The results matched exactly. I reported the peak to Kit and OS. The budget is a declared allowance in the system area. OS confirmed that it is not enforced as a quota.
- 2026-12-26T23:49Z done

## Result

The 32-page checkpoint setting kept a single writer at or below 140 KiB allocated for 300 generated edits. With a reader holding an old version, the log grew past 1 MiB. Checking at 256 KiB let the trial refuse edit 60 before writing and save it once after release.

An independent reader recovered the last acknowledged edit after each interruption. The results apply to this small record on the Mac. The installed filesystem and power loss remain unchecked.
