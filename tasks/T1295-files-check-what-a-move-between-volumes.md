---
id: T1295
title: Files — Check what a move between volumes can promise before removing a file
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:58Z
parent: T797
---

## Goal

A move on one volume can rename the selected file. Across volumes the existing operation refuses. Measure what the current copy operation can establish about a completed regular file before Files could safely offer the next step.

Use generated files on isolated Linux mounts and leave every source intact. Keep the cross-volume refusal in place. This is evidence for the source removal decision in the Files spec. No user interface, removal, recovery policy or new permanent storage.

## Done when

- [ ] Compare the current move refusal with a separate copy. Check the final name, bytes and metadata after completion, interruption and another writer changing a name. Include a slow final step or lost answer where practical. Distinguish file identity, content and durability.
- [ ] Report what the progress views can truthfully show for a completed copy that still has a source, where Kit or OS support would be needed and which decisions remain open. No source removal or automatic retry.

## Log

- 2026-12-24T06:57Z started
- 2026-12-24T06:58Z Kit synchronizes the unfinished file and then publishes the name. The routine does not sync the destination directory or return the new item’s identity. The same copy and move sources are present as in T1203, so I can reuse its checked Linux module and private tmpfs layout.
  - Checking independent copy and move requests and comparing the observed files with the progress reported by Files. No source removal or retry.
