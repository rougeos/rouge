---
id: T1143
title: Files — Keep a pending rename attached to the chosen item
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:17Z
parent: T634
---

## Goal

An edit can wait while another window changes the folder. Determine what the existing local writer will do if the earlier item is gone and a new file now has its name.

Review the gap between choosing the item and submitting the request. T715 already covers changes after submission. Keep the design round separate and use only generated folders.

## Done when

- [x] Trace what the current selection key, folder identity and writer guarantee across a delayed request. Cover a replacement at the same name, a new destination and a move away and back.
- [x] Show how to reject a stale choice without overwriting or silently renaming another item. Identify what belongs in Files and what needs a shared primitive. State the remaining limits.

## Log

- 2026-12-24T01:09Z started: Review the existing writer and window selection before connecting the rename dialog.
- 2026-12-24T01:10Z Reading T635 and T715 against current Files and Kit. Separating the owner of the original source name from the existing no-replace rule for the destination. No design or product changes.
- 2026-12-24T01:12Z FilesWindow.edit compares the one selected name, then passes the current path. FolderCache.editEntries pins the currently listed parent and checks the source name. Neither checks the original item proof. The no-replace operation still guards a late destination.
  - Kit already accepts the same open folder twice in moveWithoutReplacing with an item identity. Comparing the two public calls on generated files with existing modules only.
- 2026-12-24T01:14Z Generated APFS comparisons confirmed both cases. A rescan retained the same row object for the replacement. With a delayed rescan, even the snapshot stayed the same. Both name-only calls renamed the replacement. Supplying the original item to Kit returned otherItem for both.
  - The late target was preserved by both calls. Files also needs the original parent proof and a visit guard. Shared the 18 outcomes with T1144. This used an existing native module and real window gate with an adapter for the Linux-only writer. No design or Linux UI run.
- 2026-12-24T01:16Z Both replacements during the first observation were refused, including one after the native read. The unchanged control succeeded. The saved selection proof and selected name survived all three.
  - Keep the original directory and item, exact bytes and one visit from the shown listing. Recheck at submit and refuse a stale or unsupported choice. The existing Kit move is sufficient for these earlier changes. It cannot make the final source check and rename atomic.
  - Replay and source trace in build/t1143/README.md. The 18 outcomes matched on repeat. The separate timing trial added three cases.
- 2026-12-24T01:16Z checked: Trace what the current selection key, folder identity and writer guarantee across a delayed request. Cover a replacement at the same name, a new destination and a move away and back.
- 2026-12-24T01:16Z checked: Show how to reject a stale choice without overwriting or silently renaming another item. Identify what belongs in Files and what needs a shared primitive. State the remaining limits.
- 2026-12-24T01:16Z blocked: Awaiting Apps review of the trace and generated evidence. T1144 covers the implementation.
- 2026-12-24T01:17Z unblocked: Reviewed the source trace and the generated cases. All eight recorded files match their checksums. Both runs produced identical results.
- 2026-12-24T01:17Z done

## Result

The original name alone can match another file or a new visit to the same folder. The comparison reproduced this using generated files and the real window gate with a macOS adapter.

All 18 outcomes repeated. Three additional cases checked replacement during the first read. The existing Kit operation accepts the original item identity. Files must also check the folder and the visit.

A source change between the final check and the system rename remains possible. T1144 covers the implementation and Linux verification.
