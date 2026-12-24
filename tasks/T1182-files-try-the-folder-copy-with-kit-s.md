---
id: T1182
title: Files — Try the folder copy with Kit’s real directory handle on disk
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:31Z
parent: T797
---

## Goal

Replay T1175 with the directory creation operation from T1164 on an isolated disk filesystem. Use generated data. Include the case where a completed folder is moved into an unread part of the source. Leave the naming and Stop choices in T1163 and T1170.

Check whether the new operation can also distinguish the directory Files just made from a different directory at that name when returning to New Folder in T1177.

## Done when

- [ ] Verify the copy and refusal cases through real createFolder, identifyEntries and file copies. Check the contents and opened handles on completion and interruption. Record the tested filesystem and limits.
- [ ] Check the same-name replacement after New Folder. Explain the behavior on a disk that gives no file identity. Keep the visible browser read-only and avoid any changes to Save.

## Log

- 2026-12-24T02:30Z started
- 2026-12-24T02:31Z Checking Kit’s Linux arm64 host and replaying the generated T1175 directory cases with real folder creation. Will compare the directory handle with a replacement at the same name for T1177.
