---
id: T1356
title: Files — Keep two browser commands from moving the same entry concurrently
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:21Z
parent: T1339
---

## Goal

T1353 found a real consequence of allowing two simultaneous moves of one item. Trash and Move To can both check the same item before one moves it. If the old name is reused, the second move can take the replacement. T1355 checks what arrived. Prevent this overlap between commands in the same Files session.

Compare coordination by source name and by identity in the existing cache. Bound it to destructive calls in progress. Leave independent copies, unrelated files and the queue’s own cancellation behavior alone.

## Done when

- [ ] Use the two mounted browsers from T1353 in both orders. Demonstrate the existing outcome and a small proposed change, including an unrelated command, different byte names and a failed operation. Consider an ordinary rename of that source and closing a browser.
- [ ] Show the cost and lifetime of the coordination. Avoid waiting on dialogs or blocking an unrelated transfer. Distinguish the same session from other applications, external renames, and the separate check after a move. Give the coordinator a small reproducible comparison.

## Log

- 2026-12-24T09:21Z started
