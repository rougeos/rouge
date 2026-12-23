---
id: T641
title: Files needs an atomic rename operation that never replaces another item
status: in-progress
owner: t641-rename (kit agent)
area: kit
created: 2026-12-23
updated: 2026-12-23T06:26Z
parent: T638
---

## Goal

The owner chose a reusable Kit operation for Files in T638. JavaScript rename can replace an existing item.

Given an open directory and two entry names, rename one entry only if the destination is free. For example, renaming a.txt to b.txt when b.txt exists must preserve both, even if b.txt appeared during the request.

OS confirmed renameat2 with RENAME_NOREPLACE in a real account. Preserve Linux filename bytes. Keep app permissions and report unsupported filesystems without a replacement fallback.

## Done when

- [x] Give Apps a narrow operation and an error contract for collisions, missing sources and unsupported filesystems. No new service.
- [ ] Check both file and folder renames, concurrent creation, byte names and conflicts on Linux without touching real user data.
- [ ] Land and tell Apps the interface and commit for T635.

## Log

- 2026-12-23T06:16Z assigned: t641-rename
- 2026-12-23T06:16Z started
- 2026-12-23T06:17Z started: Reading the framework's native bindings and the Files app to propose the design.
- 2026-12-23T06:24Z Design sent to the kit coordinator; building waits for the answer.
  - The operation is a Rust function in kit-core (fs.rs), bound in the Node module off the interface thread, exported to TSX from a small package.
  - Results: renamed, exists, missing, unsupported, invalidName, failed with the system's code. No fallback to check-then-rename.
  - macOS: proposed to bind the documented exclusive rename. No new crate: libc is already in the lock.
- 2026-12-23T06:26Z The design is accepted by the coordinator and the signature sent to the apps side: renameWithoutReplacing(directory, from, to) in a new package @rouge-kit/fs, over one Rust operation in kit-core; results renamed, exists, missing, unsupported, invalidName, failed with the system's code; one system call off the interface thread and never a check-then-rename; bound on macOS to the system's exclusive rename for previews. No new crate.
- 2026-12-23T06:26Z checked: Give Apps a narrow operation and an error contract for collisions, missing sources and unsupported filesystems. No new service.
- 2026-12-23T06:26Z The kit coordinator accepted the design: @rouge-kit/fs, renameWithoutReplacing, the Rust operation in kit-core's fs module. Building.
