---
id: T1905
title: Files — Follow saved window rows across Close, Quit and restart
status: done
owner: Files lifecycle agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:04Z
parent: T1678
---

## Goal

OS reported 48 rows on the test PC after the T1770 shortcut check. An earlier reading had 47. Find out whether closing a restored browser with the keyboard leaves its row. Distinguish an unrecovered window from an explicitly closed one.

Use generated data with the real Files entry point and database in a recording host. Leave all existing user and test PC rows intact. Keep Q540 open.

## Done when

- [x] Start with a known set of saved windows. Count keys before and after close by shortcut, the close button, reopening, Quit and a fresh start with and without an offer. Compare the installed revision with current main.
- [x] Identify which sequences can account for one more row. Preserve evidence, give a short replay and say what only the installed test can establish.

## Log

- 2026-12-27T01:57Z started: Checking Files at the image pin and main. Memory pressure reads 2, so the recording replay waits for normal pressure.
- 2026-12-27T01:59Z Confirmed that the Files element in 29d4c7774 points to eed399c41. Tracking window keys and placements separately because a new window can reuse a closed window’s placement.
- 2026-12-27T02:00Z FilesWindows checks the schema at startup. The restore lookup asks SQLite for one key per offered placement until it gets a match. Only one browser opens. No production caller enumerates all saved keys.
- 2026-12-27T02:01Z The recorder initially lacked a Show transport method. With the same stub as the browser test, both eed399c41 and 1b884dbb7 passed.
  - A restore kept 47 keys. Mod-W requested one close at 47. The windowclosed event removed the focused key, leaving 46. Activate created a new key in the old placement, back to 47.
  - The button event gave the same 47 → 46 → 47. Quit kept all 47. A new process with no offer kept 47 until Activate added key 48. A matching restore then kept all 48.
- 2026-12-27T02:01Z checked: Start with a known set of saved windows. Count keys before and after close by shortcut, the close button, reopening, Quit and a fresh start with and without an offer. Compare the installed revision with current main.
- 2026-12-27T02:01Z The extra check of an already activated browser first sent the key at the first frame, before its key listener was ready. Waiting for passive effects before sending it, as the PC check used a focused browser.
- 2026-12-27T02:01Z Both revisions repeated the shortcut on a fresh activation. Without a restore offer, 47 became 48 before the key. Closing removed just that new row, 48 → 47. Reopening returned to 48 with a different key.
  - Each generated database used seven 4096-byte pages at both counts, or 28,672 bytes. That measures SQLite allocation only.
  - Warm start issued no saved-window reads on either revision. Each query through focus returned at most one row. SQLite can still scan for a placement.
- 2026-12-27T02:02Z Replay from the root with bash build/t1905/replay. The README and run-uWrXxz preserve 33 snapshots per revision and the query traces.
  - The recorder supplied the native close event. Only a PC trace of the launch, offered placements, focused key, close acknowledgement and reopened key could attribute the earlier count difference.
  - No user or PC rows touched. Q540 stays open.
- 2026-12-27T02:02Z checked: Identify which sequences can account for one more row. Preserve evidence, give a short replay and say what only the installed test can establish.
- 2026-12-27T02:04Z I repeated all five sequences at eed399c41 and 1b884dbb7. At both revisions a confirmed close took 47 rows to 46 and reopening restored 47. The generated database occupied 28 KiB at both 47 and 48 rows. That is storage. It tells us nothing about resident memory.
- 2026-12-27T02:04Z done

## Result

Closing by shortcut or button retired the focused row. Quit preserved it. Activation without a restore offer added one. The two counts on the test PC cannot establish which sequence occurred there. OS has the result. Q540 remains open.
