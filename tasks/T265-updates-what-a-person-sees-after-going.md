---
id: T265
title: Updates: what a person sees after going back to the previous version
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T00:51Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

After going back to the previous version, a person never meets a dead end. Seen on the lab machine on 2026-12-21: after 'bootc rollback' and a restart, an update to the same tag stages nothing ('No changes'), because bootc skips, on purpose, a target it already holds as booted, staged or rollback deployment (read in its source, 1.17.6, bootc_composefs/update.rs validate_update); the way forward was a second 'bootc rollback', which is instant and downloads nothing. The owner, the same day: 'there's no way we'll expose such quirks to users. Find possible solutions and I'll make a call.' Also read, not measured: after a new version fails to start and the machine falls back by itself, the failed version is held the same way and is not tried again.

## Choice

After someone goes back to the previous version, what should the system do about the version they left? (Today's updater then says 'no changes' and stays put, which nobody should ever see. In every option below people never type the updater's own commands: one update command of ours decides, and Settings and the automatic updates use it.)

1. The version left is set aside. Automatic updates skip it and take the next version when one is published. Update shows it plainly ('you went back from this version on <date>') with one button, 'Install it again', which is instant (it is still on the disk). The same happens, with its reason, when a new version fails to start and the machine falls back by itself.
2. Update always moves forward. After going back, the next update, by hand or automatic, puts the newest version back at once. Simple, but someone who went back because the new version is bad gets it again at the next automatic update, unless automatic updates are paused until they say otherwise.
3. People cannot go back at all (as on macOS and iOS). The previous version is only the safety net when a new one fails to start; then the failed version is set aside as in the first option. Dev images keep a developer command.
4. Change the updater itself (bootc, which we build from source) so that its update command selects a version it already holds. It fixes the mechanism for anyone typing its commands, but it is a patch we carry until its project takes one, and it still leaves the question of what a person sees.

Lean: 1

## Done when

- [ ] The owner has chosen what a person sees after going back (and after a version that failed to start)
- [ ] The choice is built into the one update command that people, Settings and the timer use, with a test: update, go back, then every path a person can take ends where the choice says
- [ ] The guides name no bootc command for an ordinary person

## Log

- 2026-12-21T00:51Z asked: After someone goes back to the previous version, what should the system do about the version they left? (Today's updater then says 'no changes' and stays put, which nobody should ever see. In every option below people never type the updater's own commands: one update command of ours decides, and Settings and the automatic updates use it.) (1: The version left is set aside. Automatic updates skip it and take the next version when one is published. Update shows it plainly ('you went back from this version on <date>') with one button, 'Install it again', which is instant (it is still on the disk). The same happens, with its reason, when a new version fails to start and the machine falls back by itself.; 2: Update always moves forward. After going back, the next update, by hand or automatic, puts the newest version back at once. Simple, but someone who went back because the new version is bad gets it again at the next automatic update, unless automatic updates are paused until they say otherwise.; 3: People cannot go back at all (as on macOS and iOS). The previous version is only the safety net when a new one fails to start; then the failed version is set aside as in the first option. Dev images keep a developer command.; 4: Change the updater itself (bootc, which we build from source) so that its update command selects a version it already holds. It fixes the mechanism for anyone typing its commands, but it is a patch we carry until its project takes one, and it still leaves the question of what a person sees.)
