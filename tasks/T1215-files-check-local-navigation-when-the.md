---
id: T1215
title: Files — Check local navigation when the saved window cannot change
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:13Z
parent: T1211
---

## Goal

T1211 kept a failed external Open from losing a pending Save. Check what happens when someone instead opens a folder directly in Files while SQLite cannot accept the change.

Exercise the existing controller and mounted handlers on generated data. Separate an exception at a user action from a failed render or a session ending. Keep T1207 and the choice of notices open. No production or design changes in this review.

## Done when

- [x] Try a folder press, selection, Back and Forward under a second writer and a real SQLite full condition if reproducible. Check the saved row, mounted state, history, selection, Save and queued work before and after release.
- [x] Show which errors reach Kit, which lose work, and what can be retried. Give a bounded replay and the narrowest correction if needed, with limits. No screenshots or synthetic input on the owner’s machine.

## Log

- 2026-12-24T04:04Z started
- 2026-12-24T04:06Z At 9b1e0d475 navigation updates SQLite before changing search or history. Kit catches synchronous row and press handler exceptions in its event dispatcher. I will exercise the callbacks with a mounted Files view and generated databases, keeping the host and copy producer controlled.
- 2026-12-24T04:07Z The T1211 and T1212 patches are both in 9b1e0d475. Check the current window and pending Save directly on those sources.
- 2026-12-24T04:10Z The first twelve mounted cases passed on 9b1e0d475. A second writer blocked all six actions. A full SQLite page budget blocked four, while opening a selected short name and clearing a selection still fit.
  - Each rejected write left the saved row, visible selection, filter, history, pending Save and three copies intact. I will check the independent Table cursor and completion while the restriction remains.
- 2026-12-24T04:12Z checked: Try a folder press, selection, Back and Forward under a second writer and a real SQLite full condition if reproducible. Check the saved row, mounted state, history, selection, Save and queued work before and after release.
- 2026-12-24T04:12Z All fifteen generated cases passed on macOS. Both lock conditions allowed the independent Save choice to confirm and the two active copies plus a waiting copy to finish once each. No automatic retry appeared and every explicit retry worked after release.
  - Table advances its cursor and range anchor before Files can reject a selection. Shift on the original folder after release then included the rejected folder, unlike the control. Keep the error visible to Kit so the following Open cannot run on a refused selection.
- 2026-12-24T04:12Z Coordinator independently reproduced all 15 cases. BUSY and FULL left Work selected but moved the Table cursor to the rejected row. Shift-clicking Work then selected both folders, where the control selected only Work.
  - Filed the two-row case with Kit as T1217. Leave the failed write visible to the control so a following Open cannot proceed as if the first selection succeeded.
- 2026-12-24T04:12Z Replay with bash build/t1215/replay. The report, checksums and final.log are in that folder. Kit logs synchronous handler failures. No render failure or session teardown occurred. Keep the Table anchor on a throwing callback and preserve the refusal through Open.
  - The checks used mounted JS handlers and real generated SQLite files. The host and copy producer were controlled. Native text after an input callback throws remains unverified. The choice of a notice stays with T1207.
- 2026-12-24T04:12Z checked: Show which errors reach Kit, which lose work, and what can be retried. Give a bounded replay and the narrowest correction if needed, with limits. No screenshots or synthetic input on the owner’s machine.
- 2026-12-24T04:12Z blocked: Awaiting Apps coordinator review of the navigation replay and the Kit Table range selection finding.
- 2026-12-24T04:13Z done

## Result

Independently replayed all 15 mounted cases. Ten refused writes left the browser, history, Save and queue intact. Each worked on an explicit retry. A Save and three transfers with a controlled producer finished even with the database restricted.

The rejected selection still affected the next Shift range. Kit T1217 tracks the cursor and anchor. The replay used mounted callbacks and a controlled host, leaving native text and input dispatch unverified.
