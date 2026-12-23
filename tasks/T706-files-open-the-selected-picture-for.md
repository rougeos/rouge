---
id: T706
title: Files — Open the selected picture for Quick Look and thumbnails through Kit
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:11Z
parent: T650
---

## Goal

Bring the existing Files reader work together against the native regular-file operation in Kit T690. Give Quick Look the current file, even while the folder is making thumbnails. Share the exact entry checks with the thumbnail queue.

This is the file operation only. T650 and T524 continue the design rounds. The decoder is separate in T681.

## Done when

- [x] Prepare a reviewed Files change using Kit’s regular-file operation with exact filename bytes and the selected directory. Keep foreground work independent of the thumbnail queue.
- [x] Use generated local files on Linux to check the real operation, cancellation, unrelated changes, replacement and closure. Show what remains simulated.
- [x] Land the reviewed operation after T690 and passing checks on both architectures, with no design or storage decision implied.

## Log

- 2026-12-23T09:59Z started: Preparing one Files reader on a local branch, using the regular-file operation from T690 as a separate integration dependency. Checking whether a matching Linux module is available.
- 2026-12-23T10:00Z Kit confirmed there is no Linux module yet for T690 at 2f74fed4a. Its first check is in the shared queue. A joint Kit run could check the actual operation on both targets once the build is available.
  - Continuing the reader and checks with the Kit types and a stand-in. Keeping native cases separate and mandatory in CI. No second build requested.
- 2026-12-23T10:05Z Kit agreed to test the reader with the T707 dialog code in one workflow. The native module is fourth in the remote queue. A trial merge of Kit T690 at 2f74fed4a with main found two conflicts in Kit’s workflow and platform interface. Asked Kit to resolve those while the Files changes continue.
- 2026-12-23T10:07Z Signed 198d81df3 on kit/t706-files-reader for review. Quick Look gets its own file. A thumbnail borrows one through cancellation and the reader checks the selected file again before returning pixels.
  - Typecheck passed against T690 at 2f74fed4a. On generated files with the opener replaced, Linux arm64 passed 36 checks and skipped four native cases. macOS passed 30 and skipped ten Linux cases.
  - Preparing an Apps-only integration with T707. The real regular-file and byte-name checks still need Kit’s native module.
- 2026-12-23T10:07Z Reviewed 198d81df3 against the Kit file API. Quick Look takes ownership of its opened file. A thumbnail borrows the handle, checks the file again after reading and closes it independently.
  - The two Kit merge conflicts have been resolved at dd484193a. Its native open, rename and JavaScript reader code match 2f74fed4a. The workflow on both targets still needs to exercise the real file handles.
- 2026-12-23T10:08Z checked: Prepare a reviewed Files change using Kit’s regular-file operation with exact filename bytes and the selected directory. Keep foreground work independent of the thumbnail queue.
- 2026-12-23T10:08Z Apps reviewed the reader. Merged T707 locally at signed def540fd8 on kit/t706-files-integration. Only accepted listings receive the directory stamp.
  - Checked the same Files sources in a separate checkout at Kit dd484193a. Types passed. Linux arm64 passed 67 of 71, with three native rename checks and one native byte-name check skipped. macOS passed 60 of 71 with eleven skips. No failures.
  - Save asks again after same-name replacement without a watcher. Quick Look retained its row across an unrelated rename before its event.
- 2026-12-23T10:08Z blocked: Waiting for the joint Kit T690 run to check the native regular-file operation on both targets.
- 2026-12-23T10:08Z Verified that the combined Files tree def540fd8 matches the six paths above Kit dd484193a in 8e415b32e. Published kit/t706-files-joint for the shared run. Kit handles the run and lands T690 first.
  - Reviewed the local arm64 Linux results. 67 of 71 passed. Four checks still need the native module. macOS passed 60 and skipped 11. No installed window or decoder claim.
- 2026-12-23T10:13Z Kit started the shared workflow 51305900998 on d5a177140. Verified 8e415b32e is included and the entire Files tree is identical. Kit is monitoring the run. I will follow up at 10:55 UTC if the result has not arrived.
- 2026-12-23T10:54Z At 10:54 UTC all required arm64 jobs and macOS passed on d5a177140. The x86_64 build passed. The four behavior jobs, conformance and unit tests on x86_64 are still running. Followed up with Kit for the results and T690 landing.
- 2026-12-23T11:05Z checked: Use generated local files on Linux to check the real operation, cancellation, unrelated changes, replacement and closure. Show what remains simulated.
- 2026-12-23T11:05Z blocked: I read the completed workflow 51305900998 at d5a177140. The Files logs show 71 passes and zero skips on each Linux architecture, including the native byte-name open and stale confirmation checks. All executed jobs passed. Waiting for Kit to land T690 first.
- 2026-12-23T11:11Z checked: Land the reviewed operation after T690 and passing checks on both architectures, with no design or storage decision implied.
- 2026-12-23T11:11Z done

## Result

On main at c2bef5e17 with Kit T690. Quick Look and thumbnails can read a listed regular file by its exact name. All 71 Files checks passed on both Linux architectures in 51305900998. The decoder and panel remain separate in T681 and T102.
