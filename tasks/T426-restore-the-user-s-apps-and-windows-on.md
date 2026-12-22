---
id: T426
title: Restore the user’s apps and windows on restart
status: queued
owner: kit coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T04:19Z
---

## Goal

The owner, 2026-12-21

“The compositor should also be able to restore apps and their windows on restart, like macOS does. Let’s add it as a goal and notify the kit coordinator.”

The compositor and desktop session should bring back the apps that were open and match their windows to the saved arrangement. This includes the restart after an OS update. Coordinate with OS on activation after sign-in and Apps on restoring the contents. See T412, T423, T112 and T122.

## Done when

- [ ] Propose the restart lifecycle, including which apps reopen, sign-in, missing apps or displays and failure recovery.
- [ ] Demonstrate relaunch after restart with two apps, several windows and an unfinished draft, including reachable fallback when a display is missing.

## Log

- 2026-12-22T04:19Z Placed in the plan by the coordinator, queued, to be designed as one piece with T423 and the seamless-update mechanics (T112, Q165), and shown to the owner before anything is built.
  - From the OS coordinator, facts the design is written against: after a restart nobody is signed in and a person's folder is locked, so nothing of theirs is started before sign-in; relaunching happens in the person's session, started by the session as any app start is. That path exists today, and it is the same after an OS update's restart or a going back.
  - Open on the base's side, to name and not assume: how many apps may be started at once at sign-in before the memory rules apply (D173, D197), and whether an app relaunched this way counts as started by the person for what its sandbox may do.
  - Open on the desktop's side: which restarts count, the person's control (restore or start clean), an app that does not restore itself, other toolkits' apps, a screen that is gone.
