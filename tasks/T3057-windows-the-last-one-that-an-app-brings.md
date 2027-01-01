---
id: T3057
title: Windows: the last one that an app brings forward is in front
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T14:34Z
parent: T3033
---

## Goal

After Quit, Files opens its windows again in their order. Seen once in Desktop 91’s checks: both came back whole, but the one that had been in front was behind.

Files asks for each window to come forward, the back one first. The framework leaves out a window that has the keyboard as far as it has heard. The one in front had not heard yet that the other was asked for, so its turn was dropped.

The last window that an app asks for is the one in front, in any app with several windows. A press of the person’s is still not spent on a window that is in front already (T2212).

## Done when

- [x] Two windows asked for one after the other end in that order, whichever had the keyboard, in a check that is red before
- [ ] Files’ windows come back in their order, 40 times of 40 on each processor
- [x] Asking for the window that is in front already still spends no press

## Log

- 2027-01-01T12:30Z started
- 2027-01-01T12:35Z Check written first, on branch kit/bring-order 7f31b43e93: windows asked forward one after the other, under our compositor. Running red-before on a hosted arm64 runner (gh-53138910833).
- 2027-01-01T12:58Z Cause proven: red-before run gh-53138910833 (our compositor, arm64): the request for the window in front was dropped while it was still 'in use'. Repair and checks pushed; full kit run started on the branch.
- 2027-01-01T13:00Z Second cause found by the three-window check: requests for several windows were carried out in the windows' creation order, not the order asked. Repairing.
- 2027-01-01T13:10Z Seen in every whole run since Files brings its windows back, on both processors. On main as a known fault with desktop 91; the repair has both causes and is in its run
- 2027-01-01T13:28Z Not finished: over 20 rounds the order after the desktop's own Quit is still wrong in about half, on both processors (gh-53143594756, gh-53143604418); after Command-Q it is right every time. The cause is being looked for
- 2027-01-01T13:51Z The step is found: after the desktop's Quit the app has no press in hand, so each window asks for itself, and the answers come window by window in the order they were made. The repair asks for all of them in one line, as after Command-Q. Then 20 rounds on both processors
- 2027-01-01T14:07Z After Command-Q the order is right in 20 of 20 rounds, and several windows asked forward end in their order. After the desktop's own Quit it is still wrong in many rounds on both processors (gh-53147664147, gh-53147674401). Desktop 92 does not wait for that case; one more look at what goes between the app and the desktop, then 93
- 2027-01-01T14:23Z Found by a log of what Files records (gh-53150275189): the red after the desktop's Quit is a wrong saved order. Files' last recorded focus is already the wrong window before the Quit begins. Bringing forward is not at fault there. Left for a later desktop.
- 2027-01-01T14:23Z checked: Two windows asked for one after the other end in that order, whichever had the keyboard, in a check that is red before
- 2027-01-01T14:23Z checked: Asking for the window that is in front already still spends no press
- 2027-01-01T14:23Z First part done and in desktop 92: windows asked forward end in their order, and after Command-Q Files is right every time. The rest is another fault: after the desktop's Quit Files has the wrong window as the front one already before anything closes, as if it had heard too late which one has the keyboard. A new agent looks at it for 93 (kit/focus-order)
- 2027-01-01T14:25Z Last part: a hosted arm64 run traces every focus word by window title, one red and one green round after the desktop's Quit (gh-53151545309)
- 2027-01-01T14:34Z Cause proven (gh-53151926121): during a reopening the title-Work window's keyboard gain is delivered after the compositor said it is not active, and Files records it as the last focus; the desktop's Quit then saves that order. Command-Q is right only because it runs first in the check, before any reopening. Repair: such a late gain is no focus
- 2027-01-01T14:34Z The rest is proven (gh-53151926121): a window's older word that it has the keyboard arrives late and counts as new, so the app takes the wrong window as the one in front. It happens as the windows open again, and the next Quit saves it. Being repaired for 93
