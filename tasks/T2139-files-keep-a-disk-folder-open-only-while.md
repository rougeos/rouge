---
id: T2139
title: Files — Keep a disk folder open only while a reader needs it
status: in-progress
owner: apps-files-version
area: apps
created: 2026-12-27
updated: 2026-12-27T17:00Z
parent: T2031
---

## Goal

Try Kit’s T2045 Folder.use and close with the Files directory reader from T2085. Work from a simulated opening and generated entries. Separate stopping new work from releasing the final handle.

Keep this private. No UI, mounts, real disks or personal folders.

## Done when

- [ ] Repeat the late metadata read and same-name reconnect. Count which reader still owns the folder while it closes and after the final reply. Check another reader continues.
- [ ] Give a repeatable small example. State whether the current reader can use the new interface, what needs to change and which checks require Linux.

## Log

- 2026-12-27T17:00Z started: Inspect Kit’s Folder.use and close and replay delayed size and date reads across simulated reconnects with a second reader.
