---
id: T2145
title: Settings — Recheck the revision before enabling app data changes
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T17:24Z
parent: T498
---

## Goal

Try the T1607 account switch with two generated Settings windows using the T2144 proposal. Reproduce a delayed request that would turn editing on after another window turned it off. Keep the displayed value distinct from permission to press.

Use the account work in T2008 where useful. No real accounts, password input, service calls, UI changes or new policy.

## Done when

- [x] Show that a stale request cannot reenable editing and a new revision alone cannot prevent turning it off. Cover a lost reply, a changed target, a refusal and the absence of the field.
- [x] Leave a reproducible controller example and identify the remaining checks with the actual reader, service and desktop prompt.

## Log

- 2026-12-27T17:14Z started
- 2026-12-27T17:15Z The current Kit list omits both T2144 fields. I will model the saved value and allowed direction separately, compare the two windows’ late presses with requests already sent, and check recovery without retries.
- 2026-12-27T17:17Z The model now uses the current Kit list parser and shared watcher with two proposed fields supplied in memory. A separate simulated writer covers calls beyond a single Settings instance. The first run deferred at elevated memory pressure.
- 2026-12-27T17:18Z 21 generated cases passed once pressure returned to normal. Without the revision check, an ON from revision 7 re-enabled editing at 10 after a second window switched it on at 8 and off at 9.
  - The simulated current rule returned changed and left both windows off at 9 until a fresh press. OFF from 4 still worked after an unrelated change to 5.
  - A lost answer remained uncertain with or without a matching reading. No event retried a request. The different target, missing field, permission and late press cases passed.
- 2026-12-27T17:18Z checked: Show that a stale request cannot reenable editing and a new revision alone cannot prevent turning it off. Cover a lost reply, a changed target, a refusal and the absence of the field.
- 2026-12-27T17:19Z Two extra checks exercise delayed acknowledgements. The first found that the model still offered a success from 8 beside a newer OFF at 9. The switch value was correct. I am tying the result to the operation and the reading it describes.
- 2026-12-27T17:20Z Both runs of the final example passed 23 generated cases. A result stays with its own operation and reading. Success at 8 no longer describes a later OFF at 9.
  - Replay with python3 -I -B -S build/t2145/replay.py. The handoff in build/t2145/README.md lists the checks for T2144, the installed T1607 service and the later desktop confirmation.
  - Kit may suppress an identical reread or finish a call before a slow read completes. A matching value alone cannot resolve a lost answer. The example never retries by itself.
- 2026-12-27T17:20Z checked: Leave a reproducible controller example and identify the remaining checks with the actual reader, service and desktop prompt.
- 2026-12-27T17:24Z I replayed all 23 cases and compared the call with OS a72bd1006. A late ON could undo a newer OFF without the revision check. The proposed call refused it.
  - After a lost reply the displayed value cannot say which request changed it. Wait for a new press.
- 2026-12-27T17:24Z done

## Result

Both simulated Settings windows kept the newer OFF after a delayed request and an old success. An unrelated revision change did not prevent OFF.

The saved value, writes and replies were simulated. Check the Kit reader, installed service and later desktop confirmation separately.
