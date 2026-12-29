---
id: T2661
title: Software — Wait for Update in the installed controller test
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T22:37Z
parent: T851
---

## Goal

OS saw the Software image trial fail once during T770. After Refresh the inventory can already show the new build while the service watch still reports the previous catalog. Software waits to offer Update until both agree.

Have the disposable F14 trial wait for that action before pressing it once. Keep its deadline, build checks, installation identity and job checks intact. Leave the production controller unchanged.

## Done when

- [ ] Reproduce the early press with a delayed watch. Show that the trial completes once the new mark arrives, and that a stale reading cannot start an update.
- [ ] Check the normal ordering and the changed ordering, hand the fix to Kit and OS for the joint build and verify the installed F14 result on both architectures.

## Log

- 2026-12-29T22:37Z started
- 2026-12-29T22:37Z Comparing the F14 trial with Software’s action checks and the T1349 service replay. OS saw List lead Watch by up to a second after Refresh.
