---
id: T1154
title: Files — Check when a copy from saved app data becomes visible
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:35Z
parent: T771
---

## Goal

OS proposes a fresh check after Show App Data confirmation and before a saved file is copied out. Consider a person copying a large document from a removed app while that app is installed again. Inspect when the new name appears and when a changed source record can still stop the copy.

T1152 established which data belongs to an app. Use only generated examples and the existing copy contract to see what can be done. Never remove a published destination. This is an assessment only.

## Done when

- [x] Trace a normal copy, a shared copy, a name collision, a cancellation and a changed record at the end. Distinguish a finished copy from an unpublished one. Include any behavior that differs by platform.
- [x] Report what the existing Kit and OS operations can guarantee. Identify the smallest missing piece and any product choice before changing the design.

## Log

- 2026-12-24T01:32Z started
- 2026-12-24T01:32Z Reading Kit’s copy contract beside the OS proposal in T770. A visible destination may already have been edited or replaced. No trial will remove that destination.
- 2026-12-24T01:33Z In Kit, copyWithoutReplacing resolves after a successful link, exclusive rename or macOS clone has given the file its public name. A finalizing callback can arrive after that. Shared copies have no progress callback.
  - The opened-file identity check is distinct from the future T770 record check. There is no existing approval step between copying and publication.
- 2026-12-24T01:34Z Example with generated records only. Reader installation A is removed with data kept. The person starts copying Report.txt. Installation B arrives while the original file stays unchanged. Kit can publish successfully before Files receives the reply.
  - Linux writes and shared copies use an exclusive link or rename. macOS can clone directly under the final name. A late collision cannot replace a file. Cancellation cannot recall a published result. Hidden temporary names on fallback volumes can survive a crash.
- 2026-12-24T01:34Z checked: Trace a normal copy, a shared copy, a name collision, a cancellation and a changed record at the end. Distinguish a finished copy from an unpublished one. Include any behavior that differs by platform.
- 2026-12-24T01:34Z The choice is whether a confirmed, pinned source suffices at copy start or a changed record must prevent publication.
  - For the latter Kit would need to hold an unfinished copy, including shared copies, while Files asks T770 again. Strict currentness at naming would also require OS coordination across that last interval. Never remove a published destination.
  - Source assessment only. No file operations were exercised.
- 2026-12-24T01:34Z checked: Report what the existing Kit and OS operations can guarantee. Identify the smallest missing piece and any product choice before changing the design.
- 2026-12-24T01:35Z Reviewed the Linux and macOS paths, including the final cancellation checks and the JavaScript progress delivery. A reported finalizing step is too late to rely on. Asked the owner in T1155 before requesting a change to the desktop and copy operation.
- 2026-12-24T01:35Z done

## Result

An ordinary copy can already have its name by the last progress report. A shared copy can finish with no report. No available callback can hold the file for an app record check before it appears. A completed copy remains untouched.

This was a source review. T1155 asks if a recovery copy from the original open file should finish when an app is removed or reinstalled.
