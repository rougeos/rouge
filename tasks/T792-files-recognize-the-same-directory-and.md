---
id: T792
title: Files — Recognize the same directory and selected entries after a restart
status: done
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T12:13Z
parent: T785
---

## Goal

T737 reproduced highlighting a replacement after reopening Files. D517 requires uncertainty to clear the highlight. FileFacts requires opening a regular file, while a selection can contain directories and links. T785 needs evidence for a pinned directory and exact names without opening their contents.

## Done when

- [ ] Report whether Kit can supply a durable opaque identity, or unavailable, with no following links and with exact byte keys. Reused inode numbers alone are insufficient.
- [ ] Show the result across edits, replacement of the item or parent, unsupported storage and a large selection. Coordinate the contract with Files before committing to it.

## Log

- 2026-12-23T12:13Z done

## Result

The same work as T794, filed in the same minutes: T794 holds it, with an agent on it.
