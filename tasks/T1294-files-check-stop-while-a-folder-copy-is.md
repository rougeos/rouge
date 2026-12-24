---
id: T1294
title: Files — Check Stop while a folder copy is changing files
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:58Z
parent: T797
---

## Goal

Files keeps a folder copy active through its last directory check in T1237. Verify that Stop reaches the work between files as well as during a file. A late answer to a conflict or delayed progress must not start another file or hide a different transfer.

Use a private generated folder with real file operations where possible. Leave the source, completed files and anything another writer added intact for comparison. No deletion policy, published folder commands or changes to the design. T1170 still asks what to offer for the partial folder.

## Done when

- [ ] Exercise Stop during a child copy, at a child boundary, during a pending choice and during final verification. Include Finish Then Quit, another active copy and both an isolated and a combined view. Distinguish sent bytes from files actually committed.
- [ ] Compare the source and destination after every late answer. Account for the exact point beyond which Stop cannot prevent publication. Reproduce any stale progress, early registration clear, lost work or misleading completion and propose the smallest fix.

## Log

- 2026-12-24T06:56Z started
- 2026-12-24T06:58Z Tracing T1237 at 81b3b9c54. The queue accepts confirmed bytes from failures and conflicts, but drops the same count from a canceled result or a late conflict converted to canceled. Checking both against disk with a second active job.
