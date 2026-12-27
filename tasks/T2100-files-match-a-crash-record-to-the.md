---
id: T2100
title: Files — Match a crash record to the folders still recoverable
status: queued
owner: apps-crash-recovery
area: apps
created: 2026-12-27
updated: 2026-12-27T14:58Z
parent: T1678
---

## Goal

Kit T2075 now provides the record reader that T2077 simulated. Try it with generated Files windows and activation events. Only the folders that were still open in that run may appear in a recovery offer (D559).

Use the real Kit record implementation against generated app data. Keep system unit attribution and the launch origin explicit as simulated inputs. Keep previews, the installed app and user data unchanged.

## Done when

- [ ] Exercise a first manual launch, previous background start, a failed Close write and partial desktop restore. A fresh window sharing a placement must stay separate.
- [ ] Show what happens with missing, oversized and replacement records. An old acknowledgement must leave a newer crash available. Supply a replay and the limits of the check.
