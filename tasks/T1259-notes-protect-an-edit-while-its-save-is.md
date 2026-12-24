---
id: T1259
title: Notes — Protect an edit while its save is still running
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:51Z
parent: T978
---

## Goal

A native Quit can arrive during a save. Apply the T1251 finding to the actual Notes controller from T978. Retain the rejected draft without a gap in protection. Clear a successful edit promptly without clearing any other draft.
Keep the work private pending T496. Add no UI, persistence or new platform interface. T1257 covers the separate Linux cost.

## Done when

- [x] Check Quit during a delayed save, success, rejection, Retry, overlapping readers and notification refusal or failure. Preserve a count-only localized report and previous controller cases.
- [x] Review the actual controller change against T1251, measure added calls, and record limits on ordinary Close and forced exit. Leave window integration and landing with T978 after T496.

## Log

- 2026-12-24T05:43Z started
- 2026-12-24T05:45Z Working from T978 at a07196991. The opt-in reporter runs only after an update fails and treats a false reply as an announcement. Kit requires an immediate decision even if the count stays the same.
  - I will cover update and recovery writes, including a successful save after a notification exception. Ordinary Close still needs T1248’s stable owner above the Window.
- 2026-12-24T05:47Z The original controller passed its 15 cases. With the revised assertions on that controller 8 failed, including writes after an accepted Quit. The new controller passed all 20 cases and scoped types.
  - A rejected update now keeps its editor token registered. A save, Retry or conflict copy requests the current decision first. A thrown notification still permits a write and triggers a fresh report. Refusal starts no write and leaves any earlier draft intact.
- 2026-12-24T05:47Z checked: Check Quit during a delayed save, success, rejection, Retry, overlapping readers and notification refusal or failure. Preserve a count-only localized report and previous controller cases.
- 2026-12-24T05:47Z All 16 controlled timing and outcome cases passed. At the private 75 ms SQLite timeout, Quit arrived about 15 ms into a 103 ms blocked save and waited through the failure. A successful delayed write cleared the hold and a queued Quit proceeded once. The stock timeout was zero.
  - 600 successful edits added 1,200 recording-host requests. Median handler times per block moved from 20–26 to 26–33 µs. Native overhead stays with T1257.
  - Replay in build/t1259. No active registration or UI change. Keep the editor above the Window for ordinary Close. Persistent notification failure, accepted Quit and forced exit remain outside this protection.
- 2026-12-24T05:47Z checked: Review the actual controller change against T1251, measure added calls, and record limits on ordinary Close and forced exit. Leave window integration and landing with T978 after T496.
- 2026-12-24T05:47Z blocked: Awaiting Apps review of the two-file Notes controller change. Keep live window integration and landing with T978 after T496.
- 2026-12-24T05:50Z Replayed the original 15 cases, saw eight failures using the expanded checks on the old code, then passed all 20 with the revised controller and scoped types. Checked all 16 trial cases. Modeled Quit arrived at 11 ms during an 86 ms blocked write and the rejected edit survived until Retry.
  - The recording host saw 1,200 added requests for 600 successful writes. Handler medians ranged 25–31 µs before and 35–85 µs after in this replay. Signed 0749df4fa on the private Notes branch and checked the signature and patch digest. No push pending T496.
- 2026-12-24T05:50Z done
- 2026-12-24T05:51Z Review after the trial: the Linux session warning is separate from the local Quit decision. Sent the timing concern to Kit for T1257. T978 retains the integration constraint.

## Result

The private controller protects a save before writing and keeps a rejected draft registered. A notification error still permits a save. An already accepted Quit prevents a new write.
T978 retains the window work and eventual landing. This change is local only. It does not cover permanent notification failure or a forced exit.
