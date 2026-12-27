---
id: T2090
title: Files — Move saved windows once and leave the transfer history intact
status: done
owner: apps-window-migration
area: apps
created: 2026-12-27
updated: 2026-12-27T14:39Z
parent: T1207
---

## Goal

Files keeps window state and transfers in one database. D554 puts only the window state in reserved storage. Work out how Files can move existing windows without reviving a closed window or starting work again.

Try the handoff on generated databases. Include an interruption between committing the new state and recording the change in the old database. Keep the current app and design previews unchanged.

## Done when

- [x] Check both sides of each interruption. Compare window keys, placement, selected files and sidebar sizes, including after closing a migrated window and losing the new state store.
- [x] Keep pending, claimed and answered transfers in the backed-up store without starting them. Report the replay, where the handoff must stop and any choices needed before integration.

## Log

- 2026-12-27T14:31Z started: Check the existing Files schema and interrupt a trial migration on generated data. Keep it separate from the T1207 launch trial.
- 2026-12-27T14:32Z Version 7 stores open windows, last active and last closed together with transfers. Both kinds of writes check the same version under a writer lock.
  - A version change would also stop an older session recording a transfer result. Trying a staged copy with older writers quiescent, plus stale reads and a restored backup.
- 2026-12-27T14:34Z Six generated SQLite writers stopped immediately before and after each of three commits. Restart and a second reopen reproduced both windows, selection proofs, exact names, sidebar and placement. The transfer rows still match.
  - The old version remains authoritative until its commit. The reserved copy stays unavailable until publication. Next, try a close, an older reader and losing the new store.
- 2026-12-27T14:36Z Retiring the old rows first lost both windows on interruption. Inserting missing keys revived a closed window from a stale backup. A staged copy rejected that combination and re-read the current rows under the lock after a stale read.
  - A migrated close and later reuse of its placement kept the retired key gone. Losing the reserved store after migration produced a clean start twice. Busy and full errors on either store left v7 authoritative until retry.
  - A restored pre-migration backup without a reserved store looks like a first upgrade. The trial stops unless independent evidence authorizes importing those rows.
- 2026-12-27T14:36Z checked: Check both sides of each interruption. Compare window keys, placement, selected files and sidebar sizes, including after closing a migrated window and losing the new state store.
- 2026-12-27T14:36Z My replay recovered both windows after all six interruptions. Retiring the source first lost both. Replacing missing keys revived a closed window. Four transfer rows stayed unchanged in the staged trial.
  - I asked OS and Kit whether restoring older app data can be distinguished from a first upgrade. The trial takes that evidence as an input. It cannot establish it.
- 2026-12-27T14:37Z OS confirmed that an app receives no notice of a restored backup today. The backup service is still planned. Changes to the image take effect across a restart. A user-installed update normally forwards a launch to the older running copy. Either way, keep the write lock and schema checks.
- 2026-12-27T14:38Z On a restored copy of the proposed v8 data alone, both the actual v7 FilesWindows constructor and a separate v7 claim of an older pending request threw “Unsupported Files database version”.
  - Schema, migration ID, all rows, change count and closed file bytes stayed identical. No state file was created. The older app needs a downgrade plan. No UI or queue ran.
- 2026-12-27T14:39Z Replay with bash build/t2090/replay. All four generated transfer rows matched by rowid and every field, including claims, progress and answers. Every request belonged to an older session. No queue or file operation ran.
  - Recommend a staged copy with the durable commit deciding ownership. Stop before publishing on uncertain upgrade, mismatched stores or failed writes. Resolve restoration and downgrade behavior before integration. Process interruptions and SQLite errors were simulated locally. The OS reserve and UI remain untested.
- 2026-12-27T14:39Z checked: Keep pending, claimed and answered transfers in the backed-up store without starting them. Report the replay, where the handoff must stop and any choices needed before integration.
- 2026-12-27T14:39Z I reran the trial with the version 7 window constructor and a separate claim of the pending transfer. Neither changed a byte of the newer data file or created a window database.
  - Before the migration ships, verify that the earlier release explains how to reopen the data after a rollback (D259). Startup currently throws. Added this check to the Files spec and Apps plan.
- 2026-12-27T14:39Z done

## Result

In the trial, Files copied the windows, recorded the switch in the original database and then published the copy. Both windows and four transfer records survived all six simulated interruptions.

The older version refused the newer database without modifying it. The visible explanation and the policy for restoring an older backup remain open. This trial used generated databases and did not run the transfer queue.
