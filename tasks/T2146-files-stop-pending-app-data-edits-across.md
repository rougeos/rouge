---
id: T2146
title: Files — Stop pending app data edits across open windows
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T17:24Z
parent: T771
---

## Goal

Try the T1607 and T2144 own-account reading with the Files queue. Use generated rows, a recording producer and the action checks from T1867. Keep the D535 recovery copy separate from changes to app data.

No real accounts, service calls, file operations or UI changes.

## Done when

- [x] With two views check off, lost reading, rapid off and on and a different account revision during preparation, claim, conflict, Retry and a multi-file batch. Keep already dispatched work and its actual result.
- [x] Show an unrelated row change leaves the current action alone and an authorized outgoing recovery copy still finishes from its original file. Leave a repeatable private example and any Kit gap.

## Log

- 2026-12-27T17:14Z started
- 2026-12-27T17:16Z T1867 checks the action on both sides of the queue claim. I will also exercise the later producer call and the actions offered in two views after an answer arrives.
- 2026-12-27T17:17Z The private draft watches one generated account source for both views. It ties pending actions to the current account, revision and saved switch, separately from Stop. The producer needs a final check after asynchronous preparation.
- 2026-12-27T17:18Z All 41 existing queue checks passed on the draft. A control with only the original queue sent a generated request after a change during claim. This is a boundary for the proposed Apps feature, which is absent from the current queue.
- 2026-12-27T17:19Z Two transfer readers agreed in 136 generated cases across eight account changes. No pending edit was sent after its action expired, including during a claim or a second attempt. A four-file batch kept the first two actual replies and canceled both waiting edits while Home continued.
- 2026-12-27T17:19Z checked: With two views check off, lost reading, rapid off and on and a different account revision during preparation, claim, conflict, Retry and a multi-file batch. Keep already dispatched work and its actual result.
- 2026-12-27T17:20Z An unrelated row revision left Retry and Keep Both usable. With editing off, the separate simulated recovery copy used its original open object after replacement and kept an existing destination intact. A replacement before authorization prevented dispatch. A late Stop kept the published result.
- 2026-12-27T17:21Z Replay build/t2146/replay passed twice with 41 queue checks and 145 sessions. Both views matched across 539 paired readings. The private patch applies cleanly to 7c15b7bf7.
  - Kit T2144 still needs to expose the saved value. The checks cover changes once delivered to Files. The account source, open objects and transfers were simulated. This leaves the live app unchanged.
- 2026-12-27T17:21Z checked: Show an unrelated row change leaves the current action alone and an authorized outgoing recovery copy still finishes from its original file. Leave a repeatable private example and any Kit gap.
- 2026-12-27T17:24Z I replayed the 41 queue checks and 145 generated sessions. The two transfer readers matched across 539 paired notifications. The queue rechecked the action after waiting for the claim.
  - Recheck once more after any later preparation, just before each file is changed. Files can only act on the last reading it has received.
- 2026-12-27T17:24Z done

## Result

No pending edit was sent after Files observed a change in the 136 account change cases. Two transfers already sent kept their results. The separate recovery copy kept the original content and refused a collision.

The trial used the queue with simulated account changes and file operations. The actual Kit fields and installed app are still outstanding.
