---
id: T976
title: Files — Tell which visible links can open a folder inside Home
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T18:57Z
parent: T943
---

## Goal

In an Open dialog, show a link to a file as disabled. A link to a folder lets a person enter that folder and see its real location. The table exposes visible keys and activation. Files knows a row is a link but has no target information.

Agree with Apps which layer can resolve a small set of displayed links asynchronously. Test a link to Projects beside a regular file link, a broken link and an unreadable folder. A link may change between display and activation. Preserve the exact keys and the existing rules for file operations and grants.

## Done when

- [ ] Agree on the smallest interface and its owner with Apps. Cover visible links first, cancellation on leaving, unavailable or changed results, and checking the actual destination again when entering.
- [ ] Record the supported scope and evidence for T943 and T935. Keep the first folder listing independent of link resolution. A link itself must never become the answer to a file request.

## Log

- 2026-12-23T18:55Z assigned: t641-rename
- 2026-12-23T18:56Z started
- 2026-12-23T18:57Z Read the task, the apps' trial (T943) and what the core has for reads that never return (kit_core::stuck). The interface is proposed to Apps and the kit coordinator: linkedFolders in @rouge-kit/fs, one answer a name (a folder inside Home with its real place, other, missing, unknown, invalidName).
  - The look goes name by name without a following open, and opens nothing outside Home but the folders above it. So a link to a dead disk elsewhere touches no disk.
  - A mount that hangs holds one look, for 2 s at most for the caller; the other names on it answer unknown at once.
  - The core is begun meanwhile, on kit/base-d3.
