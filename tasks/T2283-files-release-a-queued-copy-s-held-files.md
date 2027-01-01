---
id: T2283
title: Files — Release a queued copy’s held files when a volume starts closing
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2027-01-01T15:02Z
blocked: The generated volume opened but the trial timed out before a hold result. Check release, busy reuse and replacement with the installed Kit disk interface during T2031. No standalone replay is pending.
parent: T2031
---

## Goal

Use Kit T2035 with generated folders and the delayed copy from T2255. A copy can wait for a slot while someone ejects the disk. Find out when Files must release the selection and whether a later busy response leaves the same opening usable for a new action.

## Done when

- [ ] Compare ordinary access, closing during a wait, busy and a later use of the same opening, then replacement. No stale selection should start a copy or outlive its authorized opening.
- [ ] Give a repeatable nonvisual trial with Kit’s public signal. Distinguish a real held entry from a substituted host. Do not mount or eject physical media.

## Log

- 2026-12-28T02:26Z started: Tracing Kit’s per-use closing signal and the delayed claim path in Files, using generated data only.
- 2026-12-28T02:27Z I found that Kit’s example registers the folder close listener only after the hold resolves. An abort can reject the promise before that line runs. Asked Kit to show how to cover the entire lifetime, including ordinary cleanup on refusal. Check this case in the private example.
- 2026-12-28T02:27Z Kit updated its local example to listen before awaiting the selection, check for an already aborted signal and clean up in a finally block. The next Kit push is pending.
- 2026-12-28T02:28Z Found a retained Mac addon with unchanged native filesystem code and Kit fs package. Trying real local APFS holds, which cannot measure Linux mount pressure.
  - The README installs its close listener after awaiting the hold. Checking abort before and during that wait as well as the queue.
- 2026-12-28T02:32Z Kept the signed Files queue at 463dbf36c to include the cancellation retry. Kit 5c91f6122 has the new disk calls but predates that queue change.
  - Resolved the local type loader requirements. The Apps lock and then elevated memory pressure delayed the first native run. Preparing the cases offline.
- 2026-12-28T02:33Z I checked Kit’s revised example. It watches for closing before acquiring a hold, handles an already closed volume and closes the folder even when acquiring the hold fails. Kit confirmed the repair for the second T2035 change.
- 2026-12-28T02:35Z The public stand-in opened the first generated folder with the retained native module. The 7 s command limit expired before any hold comparison returned. No evidence yet about release, busy reuse or copy counts.
  - Kept a private bounded replay for review. The queue still accepts identity bytes only. Files needs to associate live holds with the specific waiting action and retire it on either closing signal. Stopped additional checks at the coordinator’s request.
- 2026-12-28T02:36Z blocked: The generated volume opened but the trial timed out before a hold result. Check release, busy reuse and replacement with the installed Kit disk interface during T2031. No standalone replay is pending.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2027-01-01T15:02Z Image 40: cannot be seen installed. Files has no way to start a copy yet, so there is no queued copy to close a volume under.
