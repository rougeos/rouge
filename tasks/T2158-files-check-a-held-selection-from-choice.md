---
id: T2158
title: Files — Check a held selection from choice to transfer on Linux
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T18:17Z
parent: T2031
---

## Goal

Try the Kit T2037 example through Files with real Linux files in a disposable directory. A later file with the same name must never receive the earlier choice.

Use the queue and producer from the Files trials. Distinguish a check on a local file system from removable media, an installed browser and a real eject.

## Done when

- [ ] A selected file reaches the native transfer unchanged. Replacing it under the same name before dispatch leaves the replacement and target untouched.
- [ ] Check that the hold ends on success and refusal. Give Kit a repeatable example with the actual file system, any limits and the result.
