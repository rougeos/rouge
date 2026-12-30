---
id: T2680
title: Files — Check what could be lost if the memory guard closes it
status: done
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T01:26Z
parent: T518
---

## Goal

OS is considering closing Files when memory is short, the last window is gone and the login service lists no active work. Before trying this, check whether every unfinished operation remains protected and all state is saved (D225, T859).

Tell OS which actions, if any, could lose work. Keep Files out of this change until both conditions hold.

## Done when

- [x] Compare current operations and saved state with the work reported to the login service, including after the last window closes.
- [x] Send OS a supported recommendation, with each gap and the evidence needed to revisit it.

## Log

- 2026-12-30T01:22Z started: Review the Files and Kit sources at 33e99ee9ec. Separate a quit request, a work report in the login service and a process receiving SIGTERM.
- 2026-12-30T01:23Z Kit accepts work locally before it asks the login service for a line (unfinished.rs, work_line.rs).
  - Each new stretch waits at least 100 ms, then the bus call takes time. A refused or failed first call leaves the app running with no line and no retry for unchanged text.
  - The list can therefore be empty during work even if Files reports every operation. The same code is in the Files image pin c921faf3da.
- 2026-12-30T01:23Z Reproduced a missing work report when saving the last copy’s result. Used the Files transfer queue, its SQLite store, a simulated producer and a recording host. A second writer blocked the first save.
  - In the ordinary path the queue cleared its report with one 100 ms retry pending. The durable row still said claimed. After Finish the report stayed through the same wait. Both retries stored the answer with one producer call.
  - This risks the record of the outcome. The copy itself had completed. Told OS to keep Files excluded. No process was ended in this check.
- 2026-12-30T01:23Z The Files sources at image pin c921faf3da match 33e99ee9ec. Home Rename and New Folder can outlive their window without reporting unfinished work.
  - Closing cancels preparation. Once Kit has the write, Files neither waits for it nor saves a request. Ending the process can lose the requested change or its outcome.
  - See folderCache.ts lines 1161–1165 and 1241–1246, windowState.ts lines 471–487 and transferQueue.ts line 353.
  - Disk open and eject belong to the disk service once sent. Closing ends the wait (Kit system/src/disks.ts lines 99–102).
  - Trash and Undo have controller tests only. The installed browser has no permanent delete, Empty Trash, Compress or network share action. Source review only.
- 2026-12-30T01:23Z Trash coverage clarified. Tests call the controller and the native filesystem helpers (homeTrash.test.mjs lines 99 and 833–850). No installed view calls useTrashSelection.
  - The existing close-during-edit test uses a stand-in writer (windowState.test.mjs lines 865–873 and 1184–1204). It checks the saved window, leaving termination during a native write untested.
- 2026-12-30T01:23Z SIGTERM bypasses the Quit question. Files ends its transfer queue in a synchronous closing handler. Kit can exit as soon as handlers settle.
  - The ordinary 200 ms limit can extend for tracked database writes up to 4 s. The unit’s 5 s timeout does not give file operations that time to finish.
  - Copies run on threads in the same process. An interrupted copy can leave a hidden partial file on FAT or exFAT. Source review only.
- 2026-12-30T01:26Z Checked the installed browser call sites. Copy and Move share a queue independent of windows, but the browser does not yet call their selection or progress controllers. The busy-save reproduction covers that queue, separate from the live Home edits.
  - Window state normally saves synchronously. A failure to retire a window logs an error and still closes it (startFiles.tsx lines 203–232). The closing handler ends the queue and closes the database without joining native writes (lines 112–141).
  - Even with complete coverage a new request can arrive after checking the list. Told OS and Kit to require Files to stop accepting work before confirming safe exit. Test concurrent launches, delayed or refused reports, native writes and pending saves on the image before reconsidering.
- 2026-12-30T01:26Z checked: Compare current operations and saved state with the work reported to the login service, including after the last window closes.
- 2026-12-30T01:26Z checked: Send OS a supported recommendation, with each gap and the evidence needed to revisit it.
- 2026-12-30T01:26Z done

## Result

Keep Files out of automatic shutdown in T518. An empty work list cannot establish that Files has finished saving.
Home edits can outlive their window without a work report. SIGTERM can arrive before the write finishes. The transfer queue also drops its report before a pending result retry. Sent OS and Kit the evidence and the checks needed to revisit this.
