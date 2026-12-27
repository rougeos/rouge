---
id: T2076
title: Files — Scope the thumbnail store to one account and each disk opening
status: done
owner: apps-cache-scope
area: apps
created: 2026-12-27
updated: 2026-12-27T16:40Z
parent: T1735
---

## Goal

Bring the private T1735 reader forward with the 100 MB limit across views (D558) and the disk replacement case from T2051. Never serve a previous drive’s image when the replacement matches its file details.

Keep the change isolated from List layout. Use Kit’s cache directory and check the current original before publishing a hit. Missing storage means memory alone.

## Done when

- [x] Check the limit in bytes including database overhead, reopen, fallback and a replacement during a delayed read or save. A new process must retain correct Home entries without reusing another drive’s pictures.
- [x] Report what can be integrated now, how to repeat the check and what needs an installed system or real disk. Leave the work for review.

## Log

- 2026-12-27T13:45Z started: Checking the earlier persistence and drive replacement trials against the current Files reader.
- 2026-12-27T13:46Z T2051 reproduced eight stale displays with matching file details. Kit T2035 and T2045 are pending.
  - A single worker will serve the account. Only Home has a stable key across starts. A different root gets a fresh identity for the life of its folder cache.
- 2026-12-27T13:48Z Ported the worker on kit/t2076-cache. The existing folder reader now supplies both the shared store and opening for each request. No List layout or foreground viewer changes.
  - The host reported elevated memory pressure before the first check. Preparing the collision and restart checks while it recovers.
- 2026-12-27T13:50Z The host recovered and all 21 focused reader tests passed. This includes checking the current original after changed content or lost access, and falling back on broken storage.
- 2026-12-27T13:51Z The two-process replacement replay displayed 22 of 22 correct colors, with zero publications from the retired reader. A delayed save for A arrived after B opened with matching metadata.
  - All 45 opened handles closed. Home needed no decodes on restart while C needed three for three distinct files. Strict Files types passed.
- 2026-12-27T13:52Z The production bundle and nested worker passed with zero warnings. A separate mixed-size fill wrote 104,040,960 bytes of generated pixels in 465 requests.
  - The one file peaked at 99,912,704 logical bytes, including 570,368 bytes of overhead and free pages. Allocated bytes peaked at 99,913,728. Reopen retained the latest three sizes and evicted the oldest. SQLite integrity passed.
- 2026-12-27T13:53Z Added a regression case with identical file details across openings and per-account cache directories, and documented the Home lifetime and memory fallback. The host signaled pressure before the expanded checks, so those are deferred until normal.
- 2026-12-27T13:54Z checked: Check the limit in bytes including database overhead, reopen, fallback and a replacement during a delayed read or save. A new process must retain correct Home entries without reusing another drive’s pictures.
- 2026-12-27T13:55Z The seven-file review patch at build/t2076/review.patch applies cleanly on main. The default replay runs the reader and replacement checks with generated files.
  - The production cap check is separate. The installed image still needs a real sign-out and restore, and replacement needs real mount and removal events.
- 2026-12-27T13:57Z All 22 final reader checks passed in a single low-priority Node process with a 48 MiB old-space limit. The extra tests cover account and opening separation and shared eviction across List, icon and column bounds. The broader optional checks remain deferred under host pressure.
  - Repeat python3 -B build/t2076/replay --reader or, at normal pressure, python3 -B build/t2076/replay for the two-process driver too. The evidence and full-cap command are in build/t2076/README.md.
- 2026-12-27T13:57Z checked: Report what can be integrated now, how to repeat the check and what needs an installed system or real disk. Leave the work for review.
- 2026-12-27T13:57Z I repeated all 22 reader checks and both simulated openings. Every picture matched, Home was reused after restart and only three files on the fresh drive needed decoding. Checking the related picture readers.
- 2026-12-27T13:58Z Pressure returned before the optional related tests started. The focused checks and restart replay are complete. Recheck the queue, Preview and Quick Look at normal pressure.
- 2026-12-27T13:59Z The related Mac checks passed when run one at a time at low priority with a 48 MiB heap. With the 22 reader cases the total was 82 passed and 11 platform skips. The installed launcher uses the shared store. The canvas stays in memory. Linux, actual media and an installed restored account still need separate checks.
- 2026-12-27T13:59Z Signed candidate 242d1c2ee on kit/t2076-cache is available for Linux integration. It includes the Home reader and chooser, with generated checks for other openings and sizes. It does not enable real external drives.
- 2026-12-27T13:59Z blocked: Awaiting the joint Linux build for 242d1c2ee and installed checks. Real disk openings depend on Kit T2035 and T2045.
- 2026-12-27T14:02Z Kit has accepted 242d1c2ee into the queue for build 42 and will check the overlap in folderCache.ts. This is not a result of the joint run.
- 2026-12-27T16:25Z Compared with the second Kit 42 candidate at a8cd74c92. Only an unrelated installed-apps test differs from the submitted Files tree. Merging the proposed List produces the exact Files inputs used in the focused checks.
- 2026-12-27T16:40Z done

## Result

On main with the forty-second version (c8de522f3): Files uses checked thumbnails again within one account and one opening of a disk, within a limit in bytes.

A real disk that is pulled out belongs to the work on external disks.
