---
id: T3057
title: Windows: the last one that an app brings forward is in front
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T13:10Z
parent: T3033
---

## Goal

After Quit, Files opens its windows again in their order. Seen once in Desktop 91’s checks: both came back whole, but the one that had been in front was behind.

Files asks for each window to come forward, the back one first. The framework leaves out a window that has the keyboard as far as it has heard. The one in front had not heard yet that the other was asked for, so its turn was dropped.

The last window that an app asks for is the one in front, in any app with several windows. A press of the person’s is still not spent on a window that is in front already (T2212).

## Done when

- [ ] Two windows asked for one after the other end in that order, whichever had the keyboard, in a check that is red before
- [ ] Files’ windows come back in their order, 40 times of 40 on each processor
- [ ] Asking for the window that is in front already still spends no press

## Log

- 2027-01-01T12:30Z started
- 2027-01-01T12:35Z Check written first, on branch kit/bring-order 7f31b43e93: windows asked forward one after the other, under our compositor. Running red-before on a hosted arm64 runner (gh-53138910833).
- 2027-01-01T12:58Z Cause proven: red-before run gh-53138910833 (our compositor, arm64): the request for the window in front was dropped while it was still 'in use'. Repair and checks pushed; full kit run started on the branch.
- 2027-01-01T13:00Z Second cause found by the three-window check: requests for several windows were carried out in the windows' creation order, not the order asked. Repairing.
- 2027-01-01T13:10Z Seen in every whole run since Files brings its windows back, on both processors. On main as a known fault with desktop 91; the repair has both causes and is in its run
