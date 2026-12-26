---
id: T1356
title: Files — Keep two browser commands from moving the same entry concurrently
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:26Z
parent: T1339
---

## Goal

T1353 found a real consequence of allowing two simultaneous moves of one item. Trash and Move To can both check the same item before one moves it. If the old name is reused, the second move can take the replacement. T1355 checks what arrived. Prevent this overlap between commands in the same Files session.

Compare coordination by source name and by identity in the existing cache. Bound it to destructive calls in progress. Leave independent copies, unrelated files and the queue’s own cancellation behavior alone.

## Done when

- [x] Use the two mounted browsers from T1353 in both orders. Demonstrate the existing outcome and a small proposed change, including an unrelated command, different byte names and a failed operation. Consider an ordinary rename of that source and closing a browser.
- [x] Show the cost and lifetime of the coordination. Avoid waiting on dialogs or blocking an unrelated transfer. Distinguish the same session from other applications, external renames, and the separate check after a move. Give the coordinator a small reproducible comparison.

## Log

- 2026-12-24T09:21Z started
- 2026-12-24T09:22Z Review found three active destructive calls in the browser paths. Move, Trash and Rename all carry an opaque source-parent identity and a canonical name. Comparing those two fields against a guard using the selected item alone, limited to the actual Kit call.
- 2026-12-24T09:23Z The original 19-case trial reproduced both moves of the replacement. In 13 mounted cases per candidate, both guards stopped the second destructive command before the host call. Closing the initiating browser kept the first command protected, and a fresh request succeeded after a controlled failure.
  - An independent Copy and a Move of a peer completed during the hold. The item-only guard also refused the other name of a hard link. The parent and exact-name pair allowed both names to move independently.
- 2026-12-24T09:25Z Both candidates passed 15 mounted cases and strict Files types. Retry against a replacement kept the original proof and refused otherItem. An outside rename still bypassed the reservation and exposed the separate native comparison gap.
  - The proposed parent-and-name guard took 0.437 microseconds per call with or without another entry held in the JS-only measurement. It released all 64 simultaneous reservations and distinguished exact byte keys from literal escapes. The comparison and private patches are ready for Apps review.
- 2026-12-24T09:25Z checked: Use the two mounted browsers from T1353 in both orders. Demonstrate the existing outcome and a small proposed change, including an unrelated command, different byte names and a failed operation. Consider an ordinary rename of that source and closing a browser.
- 2026-12-24T09:25Z checked: Show the cost and lifetime of the coordination. Avoid waiting on dialogs or blocking an unrelated transfer. Distinguish the same session from other applications, external renames, and the separate check after a move. Give the coordinator a small reproducible comparison.
- 2026-12-24T09:26Z Repeated 19 original and 15 cases per prototype. The parent and name guarded the replacement and admitted the other hard link. The item alone reversed both results.
  - On this repeat the guard cost 0.585 microseconds per call and 0.615 with another name held, against 0.151 without it. The set returned from 64 to zero entries. T1362 covers integration.
- 2026-12-24T09:26Z done

## Result

Use the verified parent and exact source name during each move. This keeps other commands independent. It cannot stop another program changing the same entry. T1355 and T1361 cover the destination checks.
