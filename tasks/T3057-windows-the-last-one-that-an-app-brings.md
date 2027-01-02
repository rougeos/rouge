---
id: T3057
title: Windows: the last one that an app brings forward is in front
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:56Z
parent: T3033
---

## Goal

After Quit, Files opens its windows again in their order. Seen once in Desktop 91’s checks: both came back whole, but the one that had been in front was behind.

Files asks for each window to come forward, the back one first. The framework leaves out a window that has the keyboard as far as it has heard. The one in front had not heard yet that the other was asked for, so its turn was dropped.

The last window that an app asks for is the one in front, in any app with several windows. A press of the person’s is still not spent on a window that is in front already (T2212).

## Done when

- [x] Two windows asked for one after the other end in that order, whichever had the keyboard, in a check that is red before
- [x] Files’ windows come back in their order, 40 times of 40 on each processor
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
- 2027-01-01T15:09Z Checks red before the repair: the told window is wrong in several rounds of twelve (gh-53154613716). Repair pushed to kit/focus-order; repeats of Files' quit and reopening on both processors next
- 2027-01-01T15:19Z Files' quit and reopening: 40 of 40 on arm64 (gh-53156585922) and 40 of 40 on x86_64 (gh-53156595744), Command-Q and the desktop's Quit 20 each. Whole kit run started on kit/focus-order
- 2027-01-01T15:19Z checked: Files’ windows come back in their order, 40 times of 40 on each processor
- 2027-01-01T15:56Z The whole run showed the first repair dropped focus where the keyboard moves without the active word (our checks' test_focus). The gain is now old only where the keyboard has gone again too; repeats started again on both processors
- 2027-01-01T16:14Z With the narrower rule: Files' quit and reopening 40 of 40 on arm64 (gh-53162087705) and 40 of 40 on x86_64 (gh-53162098891), the window checks green three times on each; with the rule taken out the told-window check is red (gh-53162165599). Whole run 53163922458 on kit/focus-order
- 2027-01-01T16:49Z Whole kit run 53163922458 on kit/focus-order 708938216b passed, every job read: no FAIL; only UNJUDGED lines are an external-disk test and two Mac display-scale checks. Ready to be landed for desktop 93
- 2027-01-01T16:52Z Read by the coordinator and joined into desktop 93 (b3ed318a56). The whole kit run 53163922458 has no failure on either processor; Files' quit and reopening is right 40 of 40 on each.
  - The guard for a window closed while it is asked forward has a check that never went red without it, so it is not proven.
  - Left: desktop 93 on main, and seen once on an image
- 2027-01-01T17:25Z Image 42, x86_64 hosted (runs 53170914200, 53170918071): Open Folder after Quit in front 5 of 5; Files' front window stayed in front after Control-Q, both menu Quits of the bar and the dock's Quit.
- 2027-01-01T17:31Z Seen on image 42: after Quit of Files with two windows, Open Folder on Downloads comes in front, 5 of 5. That is the part that desktop 92 brought. The order after the desktop's own Quit comes with desktop 93
- 2027-01-01T18:45Z Seen once more on main with image 42 (53170749604, arm64, behaviour-7): the two Files windows come back in the other order. Main has the first half of the repair only; the second is in desktop 93
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797). It is looked at once on image 43, then closed
- 2027-01-01T23:56Z Image 43, x86_64 VM: Files' Open Folder after Quit brings Downloads in front and the earlier windows back, 4 of 4 (gh-53209504049). From Software not seen: it offers no Open.
