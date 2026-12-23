---
id: T1019
title: Files — Accept a launched folder by its exact bytes
status: in-progress
owner: Files launches agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:18Z
parent: T118
---

## Goal

Kit T663 will hand a file or folder name that is not UTF-8 to an app without converting it to text. Prepare Files to accept exactly one folder in Home, using the same byte-preserving path as a folder hint in T954.

A path names the actual folder. Keep its display label separate. A real replacement character in a name is ordinary text.

## Done when

- [ ] Exercise Files launch and navigation with a real Linux folder whose name is not text, a literal replacement character and a name that looks like an escape. Keep zero, multiple, outside, parent, link, missing and malformed requests refused.
- [ ] Check delayed and canceled launches and the exact restored folder. Verify both Linux targets with Kit T663 before closing. Keep Preview presentation and the native launch encoding with their own tasks.

## Log

- 2026-12-23T20:16Z Kit accepted the path type in T663. The Kit branch changes the paths parameter in startFiles.tsx and Apps reviews that change. The Apps patch here covers FolderCache.prepareRequest and the launch checks. The existing folder hint already validates byte paths in Home.
- 2026-12-23T20:17Z started
- 2026-12-23T20:18Z prepareRequest currently refuses all bytes before prepareFolderHint. Reusing that Home and listing check, with a guard for a single text or Uint8Array value. The navigation probe applies onVisit, while the launch probe can exercise startup and reopening with a saved key.
- 2026-12-23T20:18Z Linux arm64 in a private network namespace with existing dependencies and shared locks passed scoped Files types and 125 checks without skips. The launch probe reopens the raw-byte folder by its SQLite window key. Navigation reached unique directory contents for the non-UTF-8 name, U+FFFD and the literal escape. Tightening the delayed request check to assert cancellation directly.
