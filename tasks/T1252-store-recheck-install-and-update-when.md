---
id: T1252
title: Store — Recheck Install and Update when the system app list is incomplete
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:39Z
parent: T851
---

## Goal

The job model from T851 predates the partial system inventory in T1162. Check which operations it would offer when List and Look disagree about an app.

Use generated replies with the current Kit readers and the existing job trial. Check a lost reply and a subsequent Retry. Keep the real Store, service and preview untouched.

## Done when

- [x] Replay known and incomplete inventories with current and older responses, an account copy and a system copy. Include two sources and a catalog change between reading an offer and activating it.
- [x] Show which activations reach the simulated recipient. If one can act on missing evidence, prepare and check a minimal correction in the private trial. Preserve current permitted operations, fresh retries and the rule that Store removal keeps data.

## Log

- 2026-12-24T05:32Z started
- 2026-12-24T05:33Z Compared T851 with current Kit and the OS Stage B work at c0f57a4ba. Missing image_apps reads as not-known. Older replies can still say yes or update.
  - The newer OS service expects the full installation set for Remove. Its jobs use person or itself. Main Kit still exposes the read calls only. The controlled replay will supply Stage B facts separately and preserve a copy of the earlier trial.
- 2026-12-24T05:35Z The unmodified T851 model passed its original 13 cases with today’s Kit. All original fixtures omit image_apps. Additional generated requests reached the recipient for a legacy positive Install and Update on a partial List, also after a lost answer.
  - A catalog reload accepted an old Look, even one still in flight. A changed commit could be sent as the previous Retry. A two-branch Remove passed only one installation. The current service error name and person jobs also missed the old checks.
- 2026-12-24T05:35Z checked: Replay known and incomplete inventories with current and older responses, an account copy and a system copy. Include two sources and a catalog change between reading an offer and activating it.
- 2026-12-24T05:37Z Both private copies typechecked and passed the 13 earlier cases. Generated checks recorded 48 baseline and 51 revised outcomes. The revised model made zero uncertain Install or Update calls, kept guarded account Remove with an incomplete system list, and repeated work only after fresh evidence and an explicit press.
  - Checked accepted OS 9b99af1b5. Update can guard the full branch set and need not name a commit. Positive Update with the same commit passed. Image-only copies have no account target. Which update is newer over an image copy remains with OS. The older job identity assumption is separate in T1256.
- 2026-12-24T05:37Z checked: Show which activations reach the simulated recipient. If one can act on missing evidence, prepare and check a minimal correction in the private trial. Preserve current permitted operations, fresh retries and the rule that Store removal keeps data.
- 2026-12-24T05:37Z blocked: Awaiting Apps review of the generated comparison and proposed guards. Stage B was simulated.
- 2026-12-24T05:37Z Kit picked up T1254. Its first step will provide a complete installation set or say the set is unknown, in addition to open builds. Keep synthetic fields inside the trial.
- 2026-12-24T05:39Z Verified source checksums and replayed both copies. Each passed 13 previous scenarios. The 48 baseline and 51 revised observations show no uncertain Install or Update in the revised copy.
  - Two branches reached Remove together, an unrecorded branch held it back and the replacement of the second branch stopped Retry. The known mismatch on the job initiator belongs to T1256.
- 2026-12-24T05:39Z done

## Result

The private trial now rejects an old offer and checks every installation before sending the request. A lost reply never replays the operation on its own.
These are generated replies. The live Store still needs the shared client and service.
