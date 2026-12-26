---
id: T1711
title: Images: the desktop's twenty-eighth build
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T16:03Z
---

## Goal

The image takes the desktop's twenty-eighth build, 4d1679ffb.

It brings the lock screen that takes the password, the rule that an app gets what was copied only right after a press in it, and Show in Files.

The compositor's file can be run by everyone and read by root alone from this build on.

## Done when

- [ ] The list of what the compositor offers to apps holds the new entry with its decision
- [ ] A full run on the head that is merged
- [ ] Looked at on the test PC: the lock takes the password, copy and paste between two apps, a moved Files window opens again where it was (T1706). Show in Files is answered with "no answer" until Files' own part is there (T1710)

## Log

- 2026-12-26T15:32Z reworded item 3 of 'Done when'; it was: Looked at on the test PC: the lock takes the password, copy and paste between two apps, Show in Files
- 2026-12-26T15:32Z Pinned on a branch, with the compositor's new entry for apps and its file rights. The four checks for a new desktop pass. It is pushed for its full run once the twenty-seventh is on main.
- 2026-12-26T16:02Z started
- 2026-12-26T16:03Z The twenty-seventh build is on main (93d7f6a8b); this one is on base/desktop-28 with it, pushed for its full run.
