---
id: T1256
title: Store — Keep job progress and failed apps clear through Update All
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:43Z
parent: T851
---

## Goal

OS has confirmed that an automatic download can yield to a person’s request. Its next progress value may start over. Update All can also finish while one or more app updates failed. Check how to represent these outcomes using T516 jobs.

Exercise generated snapshots through the private Store trial only. Keep the real service and design unchanged.

## Done when

- [x] Follow jobs across full snapshots, including an automatic download returning to waiting, a manual job, a cancellation that arrived too late and a new observer. Keep progress attached to the correct job.
- [x] Check success, partial completion and failure of every part, a shared runtime, an interrupted job and retained completed parts. Keep individual failures available and avoid counting the parent as another app. Report any missing service facts or Kit needs.

## Log

- 2026-12-24T05:37Z started
- 2026-12-24T05:39Z T516 at 9b99af1b5 sends a replacement list on each changed Watch answer. Downloading can restart between two answers without an observed Waiting row.
  - The service keeps its parent link internally. The published job has no parent field, so the trial will compare histories with identical visible rows and different group membership.
- 2026-12-24T05:42Z Controlled Watch replay matched the 78 → Waiting → 4 restart and a coalesced 82 → 3. The prior trial expected a store actor. It sent zero Cancel calls for a confirmed personal job, then left a completed failure pending or eligible for Retry.
  - Matching an acknowledged job ID plus app facts sent a single Cancel before the deadline. A TooLate reply left Installing or Removing to finish. Per-watch identity stopped a late first callback from replacing 7% with 82% when two subscriptions shared a lifetime.
- 2026-12-24T05:42Z checked: Follow jobs across full snapshots, including an automatic download returning to waiting, a manual job, a cancellation that arrived too late and a new observer. Keep progress attached to the correct job.
- 2026-12-24T05:43Z Both private copies passed type checks, 13 earlier cases and 26 Watch comparisons. The revised trial exposes all rows, including repeated Remove with no source, shared updates and Update All. Only distinct named apps count toward apps.
  - A shared success can leave Update All done with two app failures. Group membership is absent by design. A failed part can disappear when the parent ends. Keep the exact visible failures separately and use fresh List for installed state.
  - Replay with bash build/t1256/check before after. The trial supplies generated outcomes. It exercises neither a service nor a new command or wire reader.
- 2026-12-24T05:43Z checked: Check success, partial completion and failure of every part, a shared runtime, an interrupted job and retained completed parts. Keep individual failures available and avoid counting the parent as another app. Report any missing service facts or Kit needs.
- 2026-12-24T05:43Z blocked: Awaiting Apps coordinator review of the generated Watch comparison and handoff to T1254.
- 2026-12-24T05:43Z Replayed both trials after checking the digests. Each passed 13 existing cases and 26 comparisons. The revised Cancel reached the intended job once, even in the test where installing started before cancellation arrived.
  - Reviewed Kit 58dc1475c. Its AppJob includes the missing ID reasons, optional source, step, failed result and restart flag. There is no field showing which jobs belong to a group.
- 2026-12-24T05:43Z done

## Result

Show the latest progress and each app failure separately. In the generated replies an update of a shared runtime could succeed even when both apps failed. A new subscriber cannot reconstruct group membership.
No live updates were requested. T851 covers integration and the design.
