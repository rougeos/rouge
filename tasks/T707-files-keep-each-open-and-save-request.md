---
id: T707
title: Files — Keep each Open and Save request independent of the browser
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:11Z
parent: T659
---

## Goal

Use the real folder cache in the Files process for independent requests. A caller can go away before the first listing or while choosing. The other caller and any browser window must keep working.

Implement only the in-process behavior settled in D509. Leave the design in T659 and the choice of transport in T692. Do not grant access or write a file.

## Done when

- [x] Open two requests against one folder. Keep their navigation, selection and pending Save names separate from each other and from any browser.
- [x] Check cancellation before a list arrives, a stale confirmation, a lost caller, closing both requests and starting a new one. Return one outcome per request, with a target only on confirmation.
- [x] Review the Files code and land after checks pass on both architectures. Document the remaining work for the actual dialog and its caller.

## Log

- 2026-12-23T09:59Z started
- 2026-12-23T10:00Z Started in a clean worktree from main 71f31c387. Reusing FolderCache subscriptions and its preparation step for each folder visit. Keep each request’s visible listing, history, selection and typed name separate. The controller will accept cancellation through an AbortSignal and return a Home-relative target only on confirmation.
- 2026-12-23T10:01Z The request now uses a private immutable view of each folder visit and subscribes independently to the shared cache. Save names stay separate from selection, and confirmation rechecks the listing after the watch delay. T706 agreed to reuse the existing text-name check via a one-word export. The focused Files typecheck passed.
- 2026-12-23T10:04Z Review found that the folder cache can reuse a listing after a file has been replaced with another of the same name and kind. Check that the first Replace prompt becomes stale and the person can make a new choice. The eventual grant or write will still need its own destination check.
- 2026-12-23T10:05Z Reproduced a stale Replace against note.txt. Renaming another regular file over it left all displayed names and kinds unchanged, so the cache reused the original snapshot and the earlier prompt returned a target. Checking the existing directory metadata at publication can distinguish this case without per-row stats.
- 2026-12-23T10:05Z The cache now associates the existing directory stamp with the accepted listing. A changed stamp retires the old prompt and preserves unchanged row objects. Without a watcher, replacing note.txt by rename invalidated the old Replace. A second deliberate Replace against the new listing succeeded. No file was written by the request.
  - All 23 dialog and window-state checks passed on Linux arm64 using generated folders. macOS passed 40 dialog, cache and window-state checks with ten platform skips. Running the remaining Linux cache checks without a new native build.
- 2026-12-23T10:06Z checked: Open two requests against one folder. Keep their navigation, selection and pending Save names separate from each other and from any browser.
- 2026-12-23T10:06Z checked: Check cancellation before a list arrives, a stale confirmation, a lost caller, closing both requests and starting a new one. Return one outcome per request, with a target only on confirmation.
- 2026-12-23T10:06Z Local signed commit a777fa40b on kit/t707-files-dialog-requests is ready for review. SSH signature is present. The local Git configuration lacks an allowed signers file for verifying that signature.
  - The full Files Node checks on Linux arm64 passed 55 with three existing native rename tests skipped for lack of a matching Linux module. The Files typecheck and whitespace checks passed. The browser retained its original SQLite row, selection and cache subscription through concurrent Open and Save.
  - The request returns a Home-relative choice and performs no write or grant. Folder metadata only detects observable changes. Real windows, caller transport, access control and destination reservation remain separate. No push.
- 2026-12-23T10:06Z Reviewed a777fa40b and the failed and passing runs of the same-name replacement case. The old confirmation now leaves Save open for a new choice. With the watcher disabled, a second confirmation succeeded and the unrelated photo kept its original row.
  - Linux arm64 passed 55 checks. The three native rename cases need the shared workflow with T706 and Kit T690. The dialog returns a selection only. Reserving or writing the destination remains separate.
- 2026-12-23T10:08Z Reviewed the combined test logs and confirmed that the accepted listing retains the new directory stamp. The stale Replace case passed with the reader changes in place. Sent 8e415b32e to Kit for the combined run with T690.
- 2026-12-23T10:08Z blocked: Waiting for the shared workflow with Kit T690 to exercise the native file checks on arm64 and x86_64. T709 continues independently.
- 2026-12-23T11:05Z blocked: I read the completed workflow 51305900998 at d5a177140. The Files logs show 71 passes and zero skips on each Linux architecture, including the native byte-name open and stale confirmation checks. All executed jobs passed. Waiting for Kit to land T690 first.
- 2026-12-23T11:11Z checked: Review the Files code and land after checks pass on both architectures. Document the remaining work for the actual dialog and its caller.
- 2026-12-23T11:11Z done

## Result

On main at c2bef5e17. Callers can navigate and cancel independently with a shared folder cache. A Save confirmation for an earlier listing expires when the destination changes. Both Linux suites passed. The dialog design, transport and handoff remain in T659, T692 and T340.
