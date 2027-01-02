---
id: T3074
title: Software: a second press on Install does not cancel it
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T04:04Z
parent: T851
---

## Goal

A person presses Install, and presses again a moment later, or double clicks. The install is canceled: “Canceled.”, and nothing is installed. Cancel has come to the place where Install was.

Seen on image 40, x86_64, in two tries of two with the source held still: runs 53154810766 and 53157290511. The second press came about 0.8 seconds after the first.

After that, and after a failed install, the page offers no Install until Reload or until the person leaves it. T3051 repaired this for Remove (desktop 92).

The look stays as it is.

## Done when

- [x] A double click, and a second press within a second, on Install leave the install going, in a test that fails before and with real presses
- [x] Cancel still works by pointer and by key once a person can have seen it
- [x] After a canceled or failed install the page offers Install again without Reload, or it is shown that desktop 92 does so already

## Log

- 2027-01-01T16:12Z started
- 2027-01-01T16:16Z Cause: Cancel is drawn partly where Install was, and any press on it counted. Fault of the missing Install: a job canceled or failed left the page on what it knows without looking again (still so on joint-93; shown by a test).
  - Repair on kit/t3074-install-twice (43aec3a2ae): a Cancel counts only a press that began 1 s after it came, not a held key's repeat (kit's rule, longer time: the second press was seen at 0.8 s). Install and Update All that come back after a Cancel wait the same way. After canceled, offline, no room and like failures the page looks again; a changed or unsigned offer is kept as before.
  - Library's rows have no Update, Install or Cancel: a press there only opens the page.
  - Mac: Software's 343 tests pass, the 6 new ones seen red first. Linux and real presses: hosted runs 53164518380 (arm64), 53164529888 (x86_64).
- 2027-01-01T16:33Z checked: A double click, and a second press within a second, on Install leave the install going, in a test that fails before and with real presses
- 2027-01-01T16:33Z checked: Cancel still works by pointer and by key once a person can have seen it
- 2027-01-01T16:33Z checked: After a canceled or failed install the page offers Install again without Reload, or it is shown that desktop 92 does so already
- 2027-01-01T16:33Z Head 960513a06c. Real presses on the window with the sample catalog, both processors (runs 53166048505 arm64, 53166054937 x86_64): a press on Cancel at once leaves the install going, later by pointer and by Tab and Space it cancels. With the wait taken out the same check fails (53165298289, 53165304071). Software's node tests 343 of 343 on Linux (53164518380, 53164529888) and on the Mac. Not run: the installed image, the Command-key part of the window check (no compositor in these runs), a held key's repeat (kit's rule), the full kit run.
- 2027-01-01T16:34Z Read and accepted by the coordinator: 960513a06c. Cancel, and an Install that is back after it, take only a press that began a second after they came. Nothing looks different.
- 2027-01-01T18:14Z In kit/joint-93 (2c3d1832d1). Nobody works on it now: it waits for desktop 93 to be on main, and then to be seen on an installed image.
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797), which comes with image 43. To be seen there.
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797). It is looked at once on image 43, then closed
- 2027-01-01T20:56Z started
- 2027-01-01T23:56Z Image 43, x86_64 VM: right. A second press by double click, at 0.39 s and at about 1 s left the install going, 7 of 7; Cancel works later and Install comes back (gh-53211909497, gh-53209489105).
- 2027-01-02T04:03Z On the build of 53219419430, x86_64 VM (gh-53243808380): a second press on Install (double click, 0.4 s, 1 s) does not cancel, 4 of 4; a later Cancel cancels and Install is back without Reload, 3 of 3 (the fourth install had finished first).
- 2027-01-02T04:04Z done

## Result

A second press on Install does not cancel it: 4 of 4. A later Cancel works, and Install is back without Reload. Seen on the build of image 45, which is on main (x86_64 virtual machine): gh-53243808380.
