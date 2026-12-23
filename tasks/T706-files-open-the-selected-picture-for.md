---
id: T706
title: Files — Open the selected picture for Quick Look and thumbnails through Kit
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T09:59Z
parent: T650
---

## Goal

Bring the existing Files reader work together against the native regular-file operation in Kit T690. Give Quick Look the current file, even while the folder is making thumbnails. Share the exact entry checks with the thumbnail queue.

This is the file operation only. T650 and T524 continue the design rounds. The decoder is separate in T681.

## Done when

- [ ] Prepare a reviewed Files change using Kit’s regular-file operation with exact filename bytes and the selected directory. Keep foreground work independent of the thumbnail queue.
- [ ] Use generated local files on Linux to check the real operation, cancellation, unrelated changes, replacement and closure. Show what remains simulated.
- [ ] Land the reviewed operation after T690 and passing checks on both architectures, with no design or storage decision implied.

## Log

- 2026-12-23T09:59Z started: Preparing one Files reader on a local branch, using the regular-file operation from T690 as a separate integration dependency. Checking whether a matching Linux module is available.
