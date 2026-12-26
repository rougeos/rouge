---
id: T1746
title: Files — Check writability on held Linux files in Open
status: in-progress
owner: Files dialog agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:56Z
parent: T1741
---

## Goal

T1741 established how long Files can rely on a reading of the selected documents. Verify that the public file reader on Linux lets Files ask about the same regular file it has observed. Use generated fixtures and the existing reader only.

Keep the check advisory. The service still decides what access the app receives.

## Done when

- [ ] Compare a writable file, a read-only file, mixed selections and a byte name on Linux. Confirm that a normal same-name replacement is detected before confirmation and no file is opened for writing.
- [ ] Check the cost and open handle count on a larger selection. Give Kit a minimal missing operation if necessary. Keep the design with T659.

## Log

- 2026-12-26T17:56Z started
