---
id: T1490
title: Files: the first window opened takes the place of the one closed last
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T14:07Z
parent: T423
---

## Goal

Found by the OS side in the code, 2026-12-24, not seen on a screen yet: a Files window that is closed loses its row, and the next start gives its window a new random id. The desktop knows a window by that id, so it places the new one as new.

What is meant: the first window that Files opens while it has none takes the id of the one that was closed last. The desktop then puts it where that one was. Its folder is not part of this.

A second window beside it gets an id of its own, as today.

Waits for the owner's answer on T423, question 1. The framework needs no change: it takes the id it is given at the window's first render.

## Done when

- [ ] Files is closed with its last window and opened again: the window is where it was, with the size it had
- [ ] With two windows closed one after the other, the first new one takes the place of the last closed; the next is placed as new
- [ ] After a restart with windows open, each still comes back at its own place

## Log

- 2026-12-24T18:47Z blocked: the owner's answer on T423
- 2026-12-25T01:26Z Seen on the test PC (lab image of ab7a8fe60), a Files window at Downloads, moved, then a restart of the computer: Files opens at Home and at the place of a new window.
  - Its row is in windows.sqlite with the right folder; nobody asks for it. That comes with step 3 of T426, which is not on main yet, so item 3 here is not true today.
  - Until then every restart leaves one more row: 41 on that computer, all but one at Home. Rows that nobody will ask for again need an end, also after step 3.
- 2026-12-26T09:51Z unblocked
- 2026-12-26T09:51Z The owner said yes on T423: always back where it was (D245). Nothing of the framework is missing for this; "Give the id from the window's first render on" in kit/docs/app-structure.md says how.
- 2026-12-26T13:39Z D245 settled the placement rule. Files should keep the last closed window’s position without reopening its old folder. Checking the database and first window identity against T426 before the next implementation.
- 2026-12-26T13:46Z started
- 2026-12-26T13:49Z The current code uses the same key for SQLite writes, the first Window ID and the Open answer. Reusing that key directly would let an older controller write to the replacement. I will keep a fresh row key and save only a placement ID at explicit close.
  - Kit T426 still needs its restore launch. Existing restore keys and unrelated rows must remain available. The generated host can observe the initial ID and size, but cannot show physical placement.
- 2026-12-26T13:53Z Reproduced three failures against ab7de7994 using generated launches. Both a new first frame and a reopened Open acknowledgement used a new placement after explicit close. Kit expects the window ID shown on screen in that reply.
- 2026-12-26T13:55Z First candidate separates desktop placement from the SQLite row that owns the folder, selection and sidebar. A first frame reads only the available ID. Creating its row checks the saved windows again in case another one opened during the read.
  - The three regressions now pass. Initial Files types and 112 generated checks passed, 19 platform-specific checks skipped here. Next I am checking both close orders, concurrent startup, a failed first render and the v5 upgrade.
- 2026-12-26T13:56Z Kit clarified that an empty restore reply cannot say whether more windows will be offered later. The first candidate waited for the entire saved list to empty, which would block placement indefinitely on a database with unclaimed rows.
  - I am changing eligibility to the first new browser without another mounted or pending browser. Keep every unrelated row, and reserve each saved window’s own placement for its later restore.
- 2026-12-26T14:00Z Both close orders, an unrelated late restore, stale controller writes, a failed launch and a racing placement claim passed. A v5 database kept its saved window and pending transfer through rollback and migration to v6.
  - Using Kit’s React reconciler and a generated native host, the first window carried the retired placement ID. The Open answer resolved to the root of that window even though its SQLite key differed.
- 2026-12-26T14:00Z Kit confirms an empty initial restore does not rule out a later offer. First means no current window on an ordinary launch. Preserve dormant windows for now. T1678 tracks retiring obsolete rows once the framework can notify Files of restore requests.
- 2026-12-26T14:02Z The seven-file run passed strict types and all placement checks. One navigation fixture matched the existing T1532 failure at navigation.test.mjs line 254, where Home was still current instead of Work. Replaying unchanged and leaving that fixture for its own task.
- 2026-12-26T14:02Z The unchanged replay passed strict Files types and 228 checks across the seven suites. Another 22 Linux or native cases were skipped on the Mac. This confirms the generated first frame and acknowledgements. Verifying actual placement, display fitting and a full desktop restart still needs the desktop.
- 2026-12-26T14:03Z Signed and verified 379739246 on local kit/t1490-placement from ab7de7994. Sent the isolated patch and replay for review. No push.
  - A future desktop restore by placement ID must resolve that ID to the saved key. Unknown rows remain available, with retirement tracked under T1678. The physical checks remain open.
- 2026-12-26T14:07Z Compared the placement migration against T1637, including the transaction guard for transfer writes. The saved row key stays distinct from the ID returned to the desktop. A later desktop request for that ID must resolve the saved key before opening.
  - Testing with the T1532 fixture change at ed884997c in hosted arm64 run 51958783420. Check by 14:20 UTC. The physical position and size still depend on Kit.
