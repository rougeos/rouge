---
id: T709
title: Files — Keep Quick Look on the current version of the selected item
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T13:13Z
parent: T650
---

## Goal

Connect the current folder listing to the item Quick Look displays. Keep a picture through an unrelated rename. Change it if the file at the same name is edited or replaced. Retain the selected thumbnail while the row scrolls away.

Reuse the shared reader in T706. Keep the design in T650 and the panel in Kit T102. Use generated files and a controlled reader to exercise changes before the decoder arrives.

## Done when

- [x] Build a nonvisual source for the browser and dialogs. Keep filenames with the same display text distinct.
- [x] Exercise selection changes, file changes during a read, closing and reopening, scrolling and cancellation. Show that no superseded item or thumbnail can return.
- [x] Review the code with the shared reader and Kit panel. Land the checked Files change when its dependencies are available.

## Log

- 2026-12-23T10:06Z started
- 2026-12-23T10:06Z Working from main 7859d9759 with T706’s current openForQuickLook signature and T102 at f2f2b5fe9. The file version comes from the exact FolderEntry object, which T706 refreshes when a named picture changes. Reusing Kit’s cancellation signal and leaving decoding and panel ownership with Kit.
- 2026-12-23T10:09Z The standalone selection source uses a caller-supplied MIME hint. T524’s queue supplies a thumbnail only for the same path and exact entry. Once retained, the picture survives scrolling. Closing or changing selection aborts a pending open. Kit owns a handle after it has been returned.
  - Mac checks passed with the actual T706 reader and a controlled native open. The cases include equal labels with different byte keys, a late handoff, scrolling and a replacement under the same name. Checking the combined T706 and T707 branch with Kit T102 and T690 in an isolated copy.
- 2026-12-23T10:11Z Local signed commit 5e880820e on kit/t709-files-quick-source. The isolated integration used Files def540fd8, Kit T102 bf39c02c5 and T690 dd484193a. Those dependencies are required to typecheck. The focused typecheck passed.
  - Linux arm64 passed 23 combined checks including an actual byte filename beside its literal escape, with one existing native-only skip. macOS passed 22 and skipped two Linux checks. All four new cases ran on Linux with controlled opens and generated data. No real decoder, new native build or UI work.
- 2026-12-23T10:11Z checked: Build a nonvisual source for the browser and dialogs. Keep filenames with the same display text distinct.
- 2026-12-23T10:11Z checked: Exercise selection changes, file changes during a read, closing and reopening, scrolling and cancellation. Show that no superseded item or thumbnail can return.
- 2026-12-23T10:12Z Reviewed 5e880820e with the Kit panel and Linux results. Kit keys its content on the same identifier. A late opened handle closes once. Scrolling a selected row away does not drop its picture, and an observed replacement gets a new identifier.
  - Asked Kit to coordinate the workflow when both dependencies are available. The design and decoder remain separate.
- 2026-12-23T10:12Z blocked: Waiting for the shared reader T706 and the Kit T102 panel interface on one workflow. T711 continues with the selected item in an isolated checkout.
- 2026-12-23T10:13Z Kit will include the Files selection code in T102’s workflow once T706 lands and the panel checks are ready. Keep the first T706 and T707 run independent.
- 2026-12-23T10:21Z Checked the newer T102 revision c2c317997 against the panel Files used. Its Quick Look sample name changed, with no interface change. Notified Kit about an existing documentation conflict when combining that branch with main.
- 2026-12-23T10:34Z Prepared local joint branch kit/t709-files-navigation at 485a8794c. Verified the Quick Look source and test match 5e880820e and all other Files paths match 1c6cc68d1. The branch merges cleanly with main and with 8b601d791. Keep it local until Kit requests the T102 check.
- 2026-12-23T10:57Z Joint Files branch 2b8d7ef98 contains T709, T720, T730, T732 and T735. Checked the combined tree against both inputs. All 88 applicable arm64 Linux checks passed, with four native skips. On macOS, 79 passed and 13 were skipped. No push until T706 and T707 land.
- 2026-12-23T11:11Z Pushed kit/t709-files-views at 24736d86695671159f304a32dd65e39ec22c4f92 including main with T706 and T707. All fourteen Files paths match the prior review. Kit has the head for the combined T102 checks.
- 2026-12-23T11:17Z Verified kit/joint-train-1223k workflow 51318282845 on 7dd7e526d includes T102 b68b1d7c6 and T709/T720/T730/T732/T735 at 24736d866. The Files tree matches. Both Linux architectures were requested. Check at 11:59 UTC if no result.
- 2026-12-23T11:18Z blocked: Kit and Files are running together in 51318282845 on 7dd7e526d. The Files tree matches the reviewed branch. Awaiting the results for both Linux architectures and Kit T102 on main.
- 2026-12-23T11:37Z Confirmed the 92 Files cases passed on arm64 at 7dd7e526d. The last arm64 behaviour shard was still running at 11:36 UTC. Waiting for x86_64 and Kit T102.
- 2026-12-23T11:59Z At 11:59 UTC both builds had passed on 7dd7e526d. Six x86_64 jobs remained in progress. Requested the T102 handoff from Kit.
- 2026-12-23T12:06Z Checked 51318282845 at 7dd7e526d. All 19 executed jobs passed, including all 92 Files cases on each Linux architecture. Seven jobs were skipped. Waiting on T102 to land first.
- 2026-12-23T12:15Z blocked: Workflow 51318282845 at 7dd7e526d passed 92 Files cases on each Linux architecture. Waiting only for Kit T102 on main before landing the reviewed Files work.
- 2026-12-23T13:12Z checked: Review the code with the shared reader and Kit panel. Land the checked Files change when its dependencies are available.
- 2026-12-23T13:13Z done

## Result

Landed the selection and file-version checks in 3a82ed5f3. A later selection or folder supersedes an unfinished request. The hosted Files runs covered exact names and cancellation on both Linux architectures.

The panel design and installed experience remain in T650.
