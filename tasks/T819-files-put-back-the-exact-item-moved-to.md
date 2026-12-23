---
id: T819
title: Files — Put back the exact item moved to Home Trash
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:45Z
parent: T721
---

## Goal

Connect the Files folder model to the reversible operations in T784. Keep discarded items with the same name distinct. An undo targets the move it came from. Refuse a changed parent or a reused name rather than replacing another item.

Start with the published Kit types and controlled results in an isolated worktree. Keep app removal, a choice of alternate destination, the UI, permanent deletion and portal access separate.

## Done when

- [ ] Check exact byte names and repeated names, missing metadata, changed identities, conflicts, late results, close and reopen. Preserve the original on a refusal. Exercise the ordinary Files cache updates without relying on a watcher.
- [ ] Exercise the real Kit call in a disposable generated Home on Linux once available. Check both architectures and leave image access and isolation to T783.
