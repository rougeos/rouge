---
id: T2129
title: Settings — Compare account actions with the stage three examples on main
status: done
owner: apps-stage-three
area: apps
created: 2026-12-27
updated: 2026-12-27T16:47Z
parent: T498
---

## Goal

T2021 used proposed examples. OS T1813 now supplies the third stage on main. Compare the real example lists with the current Kit reader and a simulated Settings caller.

Check a change in allowed actions without a revision change, the last administrator and a recovered account. Use only the public example files and generated test rows. No account operations or UI work.

## Done when

- [x] Verify the lists and allowed actions a Settings caller sees. Distinguish examples on main, simulated transitions and any unsupported operations.
- [x] Check selection and stale actions in two readers, supply a replay and name remaining installed checks.

## Log

- 2026-12-27T16:30Z started: Comparing the published stage three lists with Kit, then replaying generated changes in two Settings readers without any account operations.
- 2026-12-27T16:31Z At fc0859799 the OS and Kit example files are identical. They include 14 lists and two explicitly marked stage three.
  - The own row stays at revision 7 between those examples. Its allowed actions differ. Kit also requires the displayed sign-in state for removing another account.
- 2026-12-27T16:32Z The pinned Kit reader matched all 14 public lists, including optional fields and every allowed action. On the two-administrator stage three list, a recovered administrator has no display name and allows both management actions.
  - The last administrator keeps profile and password changes only. Add and recovery-key creation occur only in stage four examples. No account service was started.
- 2026-12-27T16:32Z checked: Verify the lists and allowed actions a Settings caller sees. Distinguish examples on main, simulated transitions and any unsupported operations.
- 2026-12-27T16:33Z Prepared two subscriptions to one Kit file reader with independent selections. The first run of this part deferred for elevated Mac memory pressure. Reviewing the controls before retrying.
- 2026-12-27T16:34Z At normal pressure, two simulated windows shared one real Kit observer. The first kept its selected administrator while two actions disappeared. The second lost its selected row and cleared it.
  - An ID and revision cache incorrectly retained both old actions. Filtering out unnamed rows dropped a recovered administrator.
  - A generated Remove-only change left the revision fixed. The model rejected the old choice before the second callback and when permission returned.
- 2026-12-27T16:34Z An extended replay also checked completeness alone and replacement under the same sign-in name. Its watcher timed out waiting two seconds for the partial-list step.
  - Separating automatic file notifications from a repeatable replay using Kit’s explicit reread. No change to Kit or to the example data.
- 2026-12-27T16:36Z Two explicit reread runs matched byte for byte. With one Kit observer, the first reader saw 13 updates, then the second received a fourteenth alone. The final release cleared the shared value.
  - A watcher-only run exceeded five seconds at a different change. Its instrumented repeat passed all 14 steps. The cause of the two delays remains unknown. This does not establish installed notification timing.
- 2026-12-27T16:37Z Replay and notes are ready. On an unknown sign-in state, the model keeps Remove in the published rights but cannot confirm it as signed out. Kit requires the sign-in warning the person actually saw.
  - Check automatic delivery, stale confirmations, Remove and SetAdministrator from installed Settings later. No service, credentials, installed session or screen were exercised.
- 2026-12-27T16:37Z checked: Check selection and stale actions in two readers, supply a replay and name remaining installed checks.
- 2026-12-27T16:41Z The first independent replay deferred for Mac memory pressure. Checking the input lists and the reader separately.
- 2026-12-27T16:44Z The OS and Kit example files still match in c8de522f3. I checked the 14 lists and verified that the two stage-three own rows differ only in may. Reviewed the selection checks and compared the two matching forced-read traces.
  - Automatic delivery on macOS exceeded two and five seconds at different steps. No cause established. The running account service and installed access remain outside this trial.
- 2026-12-27T16:47Z done

## Result

All 14 published account lists matched the Kit reader. Becoming the last administrator removed two actions without changing the account revision. Two simulated Settings windows discarded stale choices.

Explicit rereads agreed. Automatic delivery exceeded the time limit twice on the Mac. Check notifications and real operations on the installed system in T498.
