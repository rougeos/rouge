---
id: T2158
title: Files — Check a held selection from choice to transfer on Linux
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T18:23Z
parent: T2031
---

## Goal

Try the Kit T2037 example through Files with real Linux files in a disposable directory. A later file with the same name must never receive the earlier choice.

Use the queue and producer from the Files trials. Distinguish a check on a local file system from removable media, an installed browser and a real eject.

## Done when

- [ ] A selected file reaches the native transfer unchanged. Replacing it under the same name before dispatch leaves the replacement and target untouched.
- [ ] Check that the hold ends on success and refusal. Give Kit a repeatable example with the actual file system, any limits and the result.

## Log

- 2026-12-27T18:18Z started
- 2026-12-27T18:20Z The local Linux add-ons I found predate holdEntries. Both guests see the shared checkout on FUSE, where Kit cannot hold the item.
  - Preparing a bounded check for an already built Kit module on the T2045 branch, using a disposable memory file system on Linux.
- 2026-12-27T18:23Z Prepared a three-case Linux trial with unchanged Kit imports and the previous Files selection, queue and producer.
  - One file stays put. Another is replaced before the producer starts, and a third immediately before Kit gets the held item. Each case checks both parents and the file for release before the volume sweep.
  - The command is with the coordinator for review. No hosted work has started.
