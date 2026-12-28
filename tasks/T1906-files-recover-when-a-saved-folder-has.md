---
id: T1906
title: Files — Recover when a saved folder has disappeared
status: done
owner: Files navigation agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:04Z
parent: T866
---

## Goal

On the signed test PC image, Files reopened a deleted test folder and said it was unavailable. Check which actions can take the person back to a working folder and which keep the saved visit for a temporary failure.

Use only generated folders and a recording host. Check the existing behavior before proposing changes. Keep the approved T866 design and the original location until the user chooses to leave.

## Done when

- [x] Reopen a missing nested folder, compare temporary failure with deletion, and restore it while waiting. Follow navigation to a surviving parent and Home. Record what happens to the stored path and selection.
- [x] Identify the smallest useful correction, if needed. Give a replay, separate existing behavior from any proposed change, and state what still needs the installed app.

## Log

- 2026-12-27T01:58Z started: Reviewing existing recovery and navigation with generated folders and a recording host.
- 2026-12-27T01:58Z The current browser shows a failed listing as plain text. The approved Retry and Go Up actions are on the T866 design branch.
  - The folder cache schedules another read every two seconds after a failure. The saved selection check starts once when the browser opens. Checking whether the highlight returns with the rows.
- 2026-12-27T02:00Z The real launcher and recording host returned to Project/Archive/Day by placement. Back and Forward started disabled. The sidebar reached Home, and Mod+Up reached the parent or took two presses past a missing parent.
  - The original path, selected name, sort and proof stayed saved during failure. The same folder returned automatically after about 1.9 seconds, but its original item stayed unselected. No identity lookup ran.
  - The available-at-launch control made one identity lookup and restored the highlight. A recreated folder did not inherit it.
- 2026-12-27T02:01Z The same loss of highlight occurs after a simulated access denial. Retrying the identity check separately on the recovered listing selected the original in both temporary cases and rejected a replacement.
  - Up saves the parent and absent child name with no proof or visible highlight. Home clears the selection. Back then returns to the failed path with no selection, and Forward returns Home.
- 2026-12-27T02:01Z checked: Reopen a missing nested folder, compare temporary failure with deletion, and restore it while waiting. Follow navigation to a surviving parent and Home. Record what happens to the stored path and selection.
- 2026-12-27T02:01Z Nine generated cases passed against current behavior. Sidebar Documents and a request to open another readable folder also work. Opening a missing folder leaves the saved visit intact.
  - A private replay and notes are in build/t1906. Consider resuming the original identity check once on the first good listing after an initial failure. Cancel on search, selection, navigation or close.
  - Keep the approved T866 actions and existing automatic retry. No product change was made. The installed Linux app still needs real identity, placement, focus, pointer, keyboard and manual Retry checks.
- 2026-12-27T02:01Z checked: Identify the smallest useful correction, if needed. Give a replay, separate existing behavior from any proposed change, and state what still needs the installed app.
- 2026-12-27T02:04Z I repeated the nine cases with generated folders in a recording host. After about 1.9 seconds the listing returned without a highlight. A separate identity check accepted the original and rejected its replacement. Home, Documents and Open reached readable folders. Enclosing Folder climbed one level per press.
- 2026-12-27T02:04Z done

## Result

Files keeps the unavailable visit until the person leaves. Automatic retry recovered the listing but skipped the selection check. T866 should repeat that check once if no newer selection, search, navigation or close intervenes. Native input and identity still need installed verification.
