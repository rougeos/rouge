---
id: T1160
title: Files — What can a folder copy preserve with the current file operations?
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:45Z
parent: T797
---

## Goal

Today the transfer queue accepts individual regular files. Find the smallest missing operations for copying a directory tree within Home without overwriting existing files or silently omitting entries.

Compare a new destination to a conflict. Include empty folders, link entries, a folder inside the source, changing files and interrupted work. Separate which files have been published from which ones are still being written.

## Done when

- [x] Trace each required step to a public Kit operation and the Files producer. Identify what is missing or would misreport progress. Distinguish a complete copy, a visible partial copy and a destination that never appeared.
- [x] Report alternative publication and interruption choices with the user impact. Leave product choices to the owner, avoid cross-volume deletion and change no real files.

## Log

- 2026-12-24T01:43Z started
- 2026-12-24T01:43Z The Linux selection check refuses even one directory in a copy batch before queuing. Kit copies a regular file only. A same-volume directory move has a separate no-replace path.
  - The current meter ignores a return from finalizing to copying. Forwarding each file’s phases directly would lose later progress.
- 2026-12-24T01:44Z A visible folder can contain finished files after cancellation. Delaying the final name avoids that result there, but a temporary sibling is also visible under D90. A crash can leave that sibling or a destination whose completion was never recorded.
  - Kit can publish individual regular files without replacing. It cannot copy a link as a link or guarantee a snapshot of a changing tree. A new folder must preserve empty subfolders and exact names. A conflict must not silently become a merge.
- 2026-12-24T01:44Z checked: Trace each required step to a public Kit operation and the Files producer. Identify what is missing or would misreport progress. Distinguish a complete copy, a visible partial copy and a destination that never appeared.
- 2026-12-24T01:44Z Priorities are a bounded Files walk with a partial outcome, a way to bind newly created directories and reject self-copies, and one cumulative progress report excluding shared bytes.
  - Left the visibility, cleanup, existing-folder and preservation choices open. Compared both publication paths with an interrupted copy. No build or file operation was tried.
- 2026-12-24T01:44Z checked: Report alternative publication and interruption choices with the user impact. Leave product choices to the owner, avoid cross-volume deletion and change no real files.
- 2026-12-24T01:45Z done

## Result

The copy queue rejects a folder before it starts any files. Reusing the single-file progress phases would stop updates after the first file finishes. The folder needs its own cumulative progress and a way to report unfinished entries.
Reviewed the public operations and the selection and copy paths. This was source review only. Keep the timing of the destination name open and check what Kit can offer independently.
