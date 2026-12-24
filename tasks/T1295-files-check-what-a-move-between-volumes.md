---
id: T1295
title: Files — Check what a move between volumes can promise before removing a file
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:03Z
parent: T797
---

## Goal

A move on one volume can rename the selected file. Across volumes the existing operation refuses. Measure what the current copy operation can establish about a completed regular file before Files could safely offer the next step.

Use generated files on isolated Linux mounts and leave every source intact. Keep the cross-volume refusal in place. This is evidence for the source removal decision in the Files spec. No user interface, removal, recovery policy or new permanent storage.

## Done when

- [x] Compare the current move refusal with a separate copy. Check the final name, bytes and metadata after completion, interruption and another writer changing a name. Include a slow final step or lost answer where practical. Distinguish file identity, content and durability.
- [x] Report what the progress views can truthfully show for a completed copy that still has a source, where Kit or OS support would be needed and which decisions remain open. No source removal or automatic retry.

## Log

- 2026-12-24T06:57Z started
- 2026-12-24T06:58Z Kit synchronizes the unfinished file and then publishes the name. The routine does not sync the destination directory or return the new item’s identity. The same copy and move sources are present as in T1203, so I can reuse its checked Linux module and private tmpfs layout.
  - Checking independent copy and move requests and comparing the observed files with the progress reported by Files. No source removal or retry.
- 2026-12-24T07:00Z First bounded arm64 replay passed. The move returned otherVolume without a copy. The explicit copy preserved all 1,048,703 bytes, ordinary permission bits and modification time. Its identity differed. The source’s extra hard link and generated extended attribute did not transfer.
  - While sync waited, Files showed all bytes in finalizing and no speed, before the destination name existed. Stop then left no name. A competing writer kept the name. Holding a published success let Stop arrive too late. Suppressing that reply in the harness left all destination bytes in place while the queue reported failed with zero credit.
  - Checking whether a renamed destination parent and a change to the published item can also precede the Files result.
- 2026-12-24T07:01Z Two Linux replays verified that a process exiting during the delayed file sync left an empty destination and all 25,165,824 bytes free. All ten generated originals remained intact. No automatic retry occurred.
  - Moving the destination folder while sync waited put the bytes into the opened folder under its new location. The requested path was empty although Files reported copied. Renaming the source during sync also left Files copying the originally opened file.
  - Before returning success, a replacement could match bytes, mode and modification time with a different Kit identity. An edit could preserve identity, size, mode and modification time with different bytes. A returned byte count establishes neither one.
- 2026-12-24T07:01Z checked: Compare the current move refusal with a separate copy. Check the final name, bytes and metadata after completion, interruption and another writer changing a name. Include a slow final step or lost answer where practical. Distinguish file identity, content and durability.
- 2026-12-24T07:02Z Keep the move refusal. Show finishing without a rate or ETA until the answer. Credit a published copy once and keep the original separate. A lost reply needs checking, not automatic retry. A successful copy cannot establish that the requested path is still current or durable.
  - The trace shows file sync before linkat, with no later directory sync. Ask Kit and OS for the identity of the published object, current folder and version evidence, a durable publication result and a conditional guarantee for the exact original before considering source removal. This leaves the product choices open.
  - Run bash build/t1295/replay. Details and limits in build/t1295/README.md. Private tmpfs beneath generated Home does not exercise actual device removal, power loss or destinations outside Home.
- 2026-12-24T07:02Z checked: Report what the progress views can truthfully show for a completed copy that still has a source, where Kit or OS support would be needed and which decisions remain open. No source removal or automatic retry.
- 2026-12-24T07:03Z Independently replayed on arm64. All ten originals survived, the destination name could move and an in-place edit preserved the exposed identity, size, permissions and time. The delayed success still completed after Stop. A suppressed reply left a complete file despite a failure result. T1297 asks about user expectations. The move remains refused.
- 2026-12-24T07:03Z done

## Result

A separate Copy published bytes into the folder Files had opened. It could not prove that the name still referred to those bytes or establish recovery after power loss. The trial used two private tmpfs mounts. Every source remained intact.
