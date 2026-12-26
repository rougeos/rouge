---
id: T1361
title: Files — Verify a restored item before confirming Put Back
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T1355
---

## Goal

Use the existing pinned destination to check the restored name and item after Kit commits a Put Back. The record is already consumed at that point. Never retry or compensate for a mismatch.

Keep an unconfirmed move distinct from a refusal that leaves Undo available. Cover an old Undo and a change at the destination.

## Done when

- [x] Show a controlled mismatch, missing item and failed read after a completed Put Back. Keep restored for a verified item. Close the handles and refresh the listing on every completed move.
- [x] Exercise the normal and numbered cases including byte names, a refused request, and a late reply. Review both Linux targets and the integration with T1355.

## Log

- 2026-12-24T09:25Z started
- 2026-12-24T09:26Z Traced the only app consumer, useTrashSelection. Kit returns restored after consuming the move. Planning to check the same open destination and exact returned Home name, recheck that the Home path still names the pinned parent, retain the record flag and retire Undo even on a mismatch.
- 2026-12-24T09:27Z The original code reported restored with the replacement at Home and the intended file elsewhere. All six new checks failed against 0b5f31d9c. Existing cases passed with two platform skips.
- 2026-12-24T09:29Z An extra controlled interleaving replaced the item while the folder refresh published. My first draft checked before the refresh and still reported success there. The candidate now checks after publishing, then confirms that the open parent still matches Home. A mismatch prompts a final listing refresh only, never another move.
- 2026-12-24T09:30Z Passed all 21 generated cases and 125 applicable macOS checks, including the moved parent, a missing destination, an unreadable item and the delayed byte-name result. Types and controller structure passed.
  - The 61 platform skips remain for the Linux integration. Both incorrect success cases now return restoreChanged with Undo consumed. The fix cannot guard a later rename after the observation.
- 2026-12-24T09:30Z checked: Show a controlled mismatch, missing item and failed read after a completed Put Back. Keep restored for a verified item. Close the handles and refresh the listing on every completed move.
- 2026-12-24T09:30Z blocked: Awaiting Apps review of fee40dd25 and the Linux arm64 and x86_64 integration checks.
- 2026-12-24T09:30Z Reviewed all three files and applied the two fixes in order on be8139882. Linux arm64 passed 40 Trash and 188 folder, window and transfer checks with no skips. Types and structure passed.
  - In a disposable Btrfs guest the five original round trips and a numbered collision worked. A controlled missing or replaced file after Put Back returned restoreChanged and a moved parent returned restoreUnverified. The listing matched disk and all bytes survived. Signed as 29c91adca.
- 2026-12-24T09:30Z blocked: Awaiting the Kit build after joint-j0, including T1355. Both hosted Linux results and main comparison remain.
- 2026-12-24T11:32Z Matched the reviewed changes to b423c8fd1 in T1373. The Apps code was unchanged through 1bd7fb761. Both targets passed 808 app tests and the same 65 Files window checks in run 51562471688.
- 2026-12-24T11:32Z checked: Exercise the normal and numbered cases including byte names, a refused request, and a late reply. Review both Linux targets and the integration with T1355.
- 2026-12-24T11:32Z blocked: Both Linux checks passed. Waiting for the Kit landing in T1373 and comparison with main.
- 2026-12-24T12:20Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified b423c8fd1 in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z done

## Result

Put Back confirms the restored item after a move, including a numbered name. A missing or different item leaves the outcome unconfirmed. Landed in 6f1f9640f.
