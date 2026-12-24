---
id: T1236
title: Files — Resume a folder walk after the destination fills up
status: queued
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:56Z
parent: T797
---

## Goal

In T1219 the third file copied on Retry but a fourth was never visited. T1225 could only simulate those last bytes. Join the actual folder walk, directory operations, queue and progress in a private Linux trial.

Use a generated tree with an empty folder, a nested file, and a name that cannot be represented as text. Keep publication, Stop and crash recovery choices open. Keep the normal Files commands disabled for folders.

## Done when

- [ ] Run the walk through a full destination and one explicit Retry. Check every resulting name and byte, including the next file after the retry. Compare a clean run and a changed destination. Keep earlier work intact and never retry automatically.
- [ ] Check real completion and failure against the meter for the whole operation, including late or absent progress. Report how continuation, child identity and release of resources work. Identify the smallest production work independent of the pending choices.
