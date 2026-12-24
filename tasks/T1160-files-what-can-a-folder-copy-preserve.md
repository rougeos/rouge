---
id: T1160
title: Files — What can a folder copy preserve with the current file operations?
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:43Z
parent: T797
---

## Goal

Today the transfer queue accepts individual regular files. Find the smallest missing operations for copying a directory tree within Home without overwriting existing files or silently omitting entries.

Compare a new destination to a conflict. Include empty folders, link entries, a folder inside the source, changing files and interrupted work. Separate which files have been published from which ones are still being written.

## Done when

- [ ] Trace each required step to a public Kit operation and the Files producer. Identify what is missing or would misreport progress. Distinguish a complete copy, a visible partial copy and a destination that never appeared.
- [ ] Report alternative publication and interruption choices with the user impact. Leave product choices to the owner, avoid cross-volume deletion and change no real files.

## Log

- 2026-12-24T01:43Z started
- 2026-12-24T01:43Z The Linux selection check refuses even one directory in a copy batch before queuing. Kit copies a regular file only. A same-volume directory move has a separate no-replace path.
  - The current meter ignores a return from finalizing to copying. Forwarding each file’s phases directly would lose later progress.
