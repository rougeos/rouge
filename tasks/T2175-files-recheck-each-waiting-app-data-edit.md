---
id: T2175
title: Files — Recheck each waiting app data edit against the account reader
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T19:26Z
parent: T771
---

## Goal

Connect the T2146 queue trial to Kit’s accepted account reader in b4426fca6 (T2154). Files can still see the old preference after another window changes it. Ask for a fresh reading before each pending edit.

Use generated account files and recorded dispatches only. Keep the recovery copy separate. Do not change Files or Settings on main.

## Done when

- [x] Compare a delayed notification using the cached reading and an explicit read at dispatch. Exercise off, rapid off and on, a missing row and an unchanged row. Record the calls and revisions without executing file actions.
- [x] Keep results for edits already sent and retire waiting edits when the reading is uncertain. Check two windows and the separate recovery path. Give a small replay and state what remains after the final read.

## Log

- 2026-12-27T19:17Z started
- 2026-12-27T19:18Z The T2146 trial relies on the last observed value. Kit now has accounts.read(), which can also supersede an earlier pending check. I will compare cached and fresh reads with notifications held, then exercise two concurrent queue slots. All dispatches will be recordings.
- 2026-12-27T19:19Z In eight comparisons with notifications held, the cached path recorded a request at revision 7 after switching off, switching off and back on, and losing the own row. The checked path stopped all three on 8 off, 9 on and an unknown reading. Both paths recorded one request for the unchanged row.
  - Overlapping reads of an unchanged file returned unknown then value. The adapter queues the checks and synchronous dispatch starts only. The 41 earlier queue cases passed.
- 2026-12-27T19:19Z checked: Compare a delayed notification using the cached reading and an explicit read at dispatch. Exercise off, rapid off and on, a missing row and an unchanged row. Record the calls and revisions without executing file actions.
- 2026-12-27T19:22Z The next comparisons cover occupied slots, a superseded check, the stored answer during Retry or Keep Both, and recovery with the switch off. The memory guard deferred this run. I am checking where the last read can still race a replacement.
- 2026-12-27T19:23Z blocked: The additional queue and race cases and replay instructions are written. Waiting for normal Mac memory pressure before running them.
- 2026-12-27T19:23Z unblocked: Pressure returned to normal. Retrying under the guard.
- 2026-12-27T19:23Z The 27 generated cases passed. Two queue subscribers agreed across 135 updates. Six busy groups kept both sent results, canceled the two remaining edits and let an ordinary Home request finish. A superseded read retired three edits despite an unchanged cache.
  - Retry and Keep Both need the extra read before replacing the saved answer too. Without it, a refused second attempt replaced a real result with canceled. With it the original answer remained.
  - The separate simulated recovery copy worked with editing off. Replacement before confirmation stopped it, while replacement after dispatch kept the original object and result.
- 2026-12-27T19:23Z Replay with python3 -I -B -S build/t2175/replay.py. All 41 earlier checks passed too.
  - A replacement after the final open without notice still let the old descriptor report 7 on and record a request. The next read gave 8 off. With notice during the read, the check gave unknown and no request went out. A fresh preference check cannot make the operation atomic.
  - This was one process, generated files, controlled notices and recorded calls. No installed service, actual transfer or rendered windows. Ready for review.
- 2026-12-27T19:23Z checked: Keep results for edits already sent and retire waiting edits when the reading is uncertain. Check two windows and the separate recovery path. Give a small replay and state what remains after the final read.
- 2026-12-27T19:26Z I replayed the private queue and read the dispatch records. All 41 earlier tests and 27 new scenarios passed. Two subscriptions agreed on 135 updates.
  - Rechecking before Retry or Keep Both preserved the previous result. Check again after preparation. Serializing just the read and the start still let two transfers run at once.
- 2026-12-27T19:26Z done

## Result

A fresh preference check stopped pending edits after the switch turned off, changed twice or disappeared. Already sent edits kept their results. The recovery copy remained a separate choice.

Changing the account file after the final open can still overlap dispatch. This is a preference check in a single process with generated accounts and recorded calls. It cannot revoke an operation atomically.
