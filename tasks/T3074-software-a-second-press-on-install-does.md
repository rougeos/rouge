---
id: T3074
title: Software: a second press on Install does not cancel it
status: in-progress
owner: apps-software
area: apps
created: 2027-01-01
updated: 2027-01-01T16:16Z
parent: T851
---

## Goal

A person presses Install, and presses again a moment later, or double clicks. The install is canceled: “Canceled.”, and nothing is installed. Cancel has come to the place where Install was.

Seen on image 40, x86_64, in two tries of two with the source held still: runs 53154810766 and 53157290511. The second press came about 0.8 seconds after the first.

After that, and after a failed install, the page offers no Install until Reload or until the person leaves it. T3051 repaired this for Remove (desktop 92).

The look stays as it is.

## Done when

- [ ] A double click, and a second press within a second, on Install leave the install going, in a test that fails before and with real presses
- [ ] Cancel still works by pointer and by key once a person can have seen it
- [ ] After a canceled or failed install the page offers Install again without Reload, or it is shown that desktop 92 does so already

## Log

- 2027-01-01T16:12Z started
- 2027-01-01T16:16Z Cause: Cancel is drawn partly where Install was, and any press on it counted. Fault of the missing Install: a job canceled or failed left the page on what it knows without looking again (still so on joint-93; shown by a test).
  - Repair on kit/t3074-install-twice (43aec3a2ae): a Cancel counts only a press that began 1 s after it came, not a held key's repeat (kit's rule, longer time: the second press was seen at 0.8 s). Install and Update All that come back after a Cancel wait the same way. After canceled, offline, no room and like failures the page looks again; a changed or unsigned offer is kept as before.
  - Library's rows have no Update, Install or Cancel: a press there only opens the page.
  - Mac: Software's 343 tests pass, the 6 new ones seen red first. Linux and real presses: hosted runs 53164518380 (arm64), 53164529888 (x86_64).
