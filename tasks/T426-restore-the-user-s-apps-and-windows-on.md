---
id: T426
title: Restore the user’s apps and windows on restart
status: queued
owner: kit coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T04:18Z
---

## Goal

The owner, 2026-12-21

“The compositor should also be able to restore apps and their windows on restart, like macOS does. Let’s add it as a goal and notify the kit coordinator.”

The compositor and desktop session should bring back the apps that were open and match their windows to the saved arrangement. This includes the restart after an OS update. Coordinate with OS on activation after sign-in and Apps on restoring the contents. See T412, T423, T112 and T122.

## Done when

- [ ] Propose the restart lifecycle, including which apps reopen, sign-in, missing apps or displays and failure recovery.
- [ ] Demonstrate relaunch after restart with two apps, several windows and an unfinished draft, including reachable fallback when a display is missing.
