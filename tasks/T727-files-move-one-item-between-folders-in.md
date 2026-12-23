---
id: T727
title: Files — Move one item between folders in Home without overwriting
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:33Z
parent: T726
---

## Goal

Use Kit’s T726 operation for a single move between two open folders in Home. Start with generated data and the agreed interface while Kit prepares the implementation. This is a file operation only. Leave the interaction, Trash, cross-volume copies and access policy separate.

A move should update both visible folders and invalidate cached subfolders. Preserve all entries on conflict. Never follow a folder link to reach a different destination.

## Done when

- [ ] Move a file and a folder with exact names between two generated directories. Show both listings update without a watcher event and any affected subfolders are rechecked.
- [ ] Check a missing destination, a competing name, a folder moved into itself and a refusal across volumes. Keep all existing data. No replacement or copy-and-delete fallback.
- [ ] Check the actual Kit call with generated Linux fixtures and land on passing checks on both architectures. Do not wire it to real user actions.

## Log

- 2026-12-23T10:32Z started
- 2026-12-23T10:33Z Starting from def540fd8 with the pending listing reader. Kit #4916 gives two entries with directory handles and exact names. Files will preserve the existing key at the destination, return MoveResult and invalidate both affected listings and subtrees on success. No destination preflight, copy or UI.
