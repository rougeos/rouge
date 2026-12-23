---
id: T785
title: Files — Restore only selections that still identify the same item
status: queued
owner: Files restoration agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:05Z
parent: T737
---

## Goal

T739 settled the highlight. Reopen a saved window with the same folder, order and work. Confirm the parent and selected items at that location before restoring each highlight. A filename, kind or reusable inode alone is insufficient.

Keep unavailable folders recoverable. An old database without proof must open safely. Do not select a replacement or override newer input while checking.

## Done when

- [ ] Cover edits in place, replacements, changed parent, missing or unavailable entries, mixed selections and exact byte names. Never open or change an item to restore a highlight.
- [ ] Upgrade an older database without losing other windows or unrelated work. Measure 1, 100 and 12,000 selections against T740 and exercise restart and late results. Verify on both Linux architectures.
