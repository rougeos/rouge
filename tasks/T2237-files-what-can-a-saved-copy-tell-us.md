---
id: T2237
title: Files — What can a saved copy tell us after an uncertain eject?
status: done
owner: apps-copy-wake
area: apps
created: 2026-12-27
updated: 2026-12-27T22:58Z
parent: T2031
---

## Goal

A copy to an external disk finished. On wake the system cannot confirm the disk’s writes. Reopen Files and see whether the saved transfer can be tied to the disk and kept separate from a copy to the same path on another drive.

Compare a confirmed eject, a failure marked after_sleep and a missing outcome. Keep the copy result separate from the system’s permission to unplug.

## Done when

- [x] Use the actual Files request store and generated volumes. Check what survives a new process including when two destinations share a name. Count repeat attempts and identify any ambiguity in the saved evidence.
- [x] Compare the smallest additional evidence needed if there is a gap. Leave a repeatable case and explain what only the installed system can establish. No storage decision or change to the design.

## Log

- 2026-12-27T22:51Z started: I will compare the actual SQLite request history after a fresh start with generated disk states for two same-named destinations. I will count any repeat calls separately from the saved result.
- 2026-12-27T22:53Z The request store keeps the copy path and result. The transfer queue supplies the live destination binding separately. The disk service uses an attachment and an opening while a volume is open, and an eject number in its final record. I will compare those identifiers across a restart.
- 2026-12-27T22:55Z Two generated histories reversed the destination order. Both saved the same pair of answered copy payloads. Matching the name and path picked both records for a single uncertain eject.
  - Each history made two original producer calls. Two later processes each had two readers, zero live jobs and zero repeat calls. All sixteen attempts to claim old evidence were refused across both histories and restarts.
- 2026-12-27T22:55Z checked: Use the actual Files request store and generated volumes. Check what survives a new process including when two destinations share a name. Count repeat attempts and identify any ambiguity in the saved evidence.
- 2026-12-27T22:56Z The private comparison tied each request attempt to its destination attachment, volume and opening, then to the eject observed while that opening was closing. Both readers identified the single uncertain copy in either order.
  - The final disk record omits the opening. Missing closing evidence leaves the link unknown. A later successful eject allowed removal for that new event while the older result had disappeared. The original copy remained answered.
  - The replay uses generated producer answers and system states. Installed checks still need disposable media, real file readback and event delivery across wake and restart. No storage or design change.
- 2026-12-27T22:56Z checked: Compare the smallest additional evidence needed if there is a gap. Leave a repeatable case and explain what only the installed system can establish. No storage decision or change to the design.
- 2026-12-27T22:57Z I reran both destination orders and matched the recorded results. Two fresh processes saw both answered requests. The queue made no further calls and refused all 16 attempts to claim saved answers.
  - The proposal’s final volume labels omit the opening. Only the additional link to an observed closing identified the affected copy in these examples. The simulated producer and disk events cannot confirm file contents.
- 2026-12-27T22:58Z done

## Result

Files restored both copy results twice without repeating a copy. A path matched both disks. A separate link to the closing event identified which copy had unconfirmed writes in the trial.
The finding landed in 1ef413b51. File readback, delivery of real events and the choice of what to save remain open in T2031.
