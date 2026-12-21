---
id: T265
title: Updates: what a person sees after going back to the previous version
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T09:40Z
---

## Goal

After going back to the previous version, a person never meets a dead end.

Seen on the lab machine on 2026-12-21:
- after 'bootc rollback' and a restart, an update to the same tag stages nothing ('No changes'), because bootc skips, on purpose, a target it already holds as booted, staged or rollback deployment (read in its source, 1.17.6, bootc_composefs/update.rs validate_update);
- the way forward was a second 'bootc rollback', which is instant and downloads nothing.

The owner, the same day: 'there's no way we'll expose such quirks to users. Find possible solutions and I'll make a call.'

Also read, not measured: after a new version fails to start and the machine falls back by itself, the failed version is held the same way and is not tried again.

## Choice

After someone goes back to the previous version, what should the system do about the version they left?

(Today's updater then says 'no changes' and stays put, which nobody should ever see. In every option below people never type the updater's own commands: one update command of ours decides, and Settings and the automatic updates use it.)

1. The version left is set aside. Automatic updates skip it and take the next version when one is published. Update shows it plainly ('you went back from this version on <date>') with one button, 'Install it again', which is instant (it is still on the disk). The same happens, with its reason, when a new version fails to start and the machine falls back by itself.
2. Update always moves forward. After going back, the next update, by hand or automatic, puts the newest version back at once. Simple, but someone who went back because the new version is bad gets it again at the next automatic update, unless automatic updates are paused until they say otherwise.
3. People cannot go back at all (as on macOS and iOS). The previous version is only the safety net when a new one fails to start; then the failed version is set aside as in the first option. Dev images keep a developer command.
4. Change the updater itself (bootc, which we build from source) so that its update command selects a version it already holds. It fixes the mechanism for anyone typing its commands, but it is a patch we carry until its project takes one, and it still leaves the question of what a person sees.

Lean: 1

## Answer

- 2026-12-21T03:46Z wrote: After a rollback: 1. Never autoupdate again to the broken version. 2. In the settings, we'll still show it as a possible update, but with a big warning about what happened (and no prompts for the user to update). 3. We'll send telemetry back about what went wrong, and the precise version. 4. When a new update becomes available, we can auto-update again, but keep the last known good version as possible rollback.

## Done when

- [x] The owner has chosen what a person sees after going back (and after a version that failed to start)
- [ ] The choice is built into the one update command that people, Settings and the timer use, with a test: update, go back, then every path a person can take ends where the choice says
- [ ] The guides name no bootc command for an ordinary person

## Log

- 2026-12-21T00:51Z asked: After someone goes back to the previous version, what should the system do about the version they left?
  - (Today's updater then says 'no changes' and stays put, which nobody should ever see. In every option below people never type the updater's own commands: one update command of ours decides, and Settings and the automatic updates use it.)
  - (1: The version left is set aside. Automatic updates skip it and take the next version when one is published. Update shows it plainly ('you went back from this version on <date>') with one button, 'Install it again', which is instant (it is still on the disk). The same happens, with its reason, when a new version fails to start and the machine falls back by itself.;
  - 2: Update always moves forward. After going back, the next update, by hand or automatic, puts the newest version back at once. Simple, but someone who went back because the new version is bad gets it again at the next automatic update, unless automatic updates are paused until they say otherwise.;
  - 3: People cannot go back at all (as on macOS and iOS). The previous version is only the safety net when a new one fails to start; then the failed version is set aside as in the first option. Dev images keep a developer command.;
  - 4: Change the updater itself (bootc, which we build from source) so that its update command selects a version it already holds. It fixes the mechanism for anyone typing its commands, but it is a patch we carry until its project takes one, and it still leaves the question of what a person sees.)
- 2026-12-21T03:46Z answered: After a rollback: 1. Never autoupdate again to the broken version.
  - 2. In the settings, we'll still show it as a possible update, but with a big warning about what happened (and no prompts for the user to update).
  - 3. We'll send telemetry back about what went wrong, and the precise version.
  - 4. When a new update becomes available, we can auto-update again, but keep the last known good version as possible rollback.
- 2026-12-21T03:48Z checked: The owner has chosen what a person sees after going back (and after a version that failed to start)
- 2026-12-21T03:48Z Coordinator: the owner's answer recorded as D185, with the addition typed afterwards (an error signature reported, and automatic updates only to an image whose list of fixes includes it) as a direction with its open points in Q172:
  - how a signature is made, what it is when a person went back by choice, who writes an image's list of fixes, and what bounds the wait when no image claims the fix.
  - Building: after T262, as one update command of ours used by people, Settings and the timer. The report itself depends on the reporting system (D138, Q129)
- 2026-12-21T09:40Z Coordinator: two things arrive here from T270. (1) Removing a leftover entries.staged becomes a step of the update command, before it stages (the cleaner written for T270 is parked on base/staged-cleaner with its tests and its open findings). (2) After an updater command that failed, the update command refuses another try until a restart: both outside readers showed that a transient write error on the EFI partition during an exchange, followed by a second command in the same start, frees what the disk still names as the live entries
