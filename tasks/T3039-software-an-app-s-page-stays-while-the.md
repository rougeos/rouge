---
id: T3039
title: Software: an app’s page stays while the list is read again
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T13:05Z
parent: T3037
---

## Goal

When the list of installed apps is read again, for example because another app was installed, the page of an app goes empty for a moment and comes back at its top. Found by a test on main, 2027-01-01. Discover, Search and Library were repaired in T3037.

The page is to stay as it is meanwhile, with its place. What can be pressed stays off until the new answer is there, as today, so that nothing acts on an old one.

The line above the list in Updates is to be looked at too: it may say for a moment that update information is incomplete.

## Done when

- [x] A test on the whole app shows the page mounted, with its words unchanged, through a reread, and fails on main
- [x] No press acts on an answer that is being replaced
- [x] The line in Updates does not change for a reread

## Log

- 2027-01-01T11:39Z started: Next for the agent that made T3037.
- 2027-01-01T11:45Z The app's page now stays through a reread, with its words and place. Presses are off until the new answer.
  - Remove no longer takes the place of Install or Update: it has its own place below.
  - Software's tests pass on the Mac (328 with the first tests; 16 in the reread file). Hosted check started on branch kit/t3039-app-page.
- 2027-01-01T11:45Z checked: A test on the whole app shows the page mounted, with its words unchanged, through a reread, and fails on main
- 2027-01-01T11:45Z checked: No press acts on an answer that is being replaced
- 2027-01-01T11:45Z checked: The line in Updates does not change for a reread
- 2027-01-01T11:57Z Run 53133821480 on e17b8015aa passed: Software's unit tests and screens on both architectures; the 11 new tests ran on both. Ready for the coordinator's review.
- 2027-01-01T11:58Z Made and green on both processors: kit/t3039-app-page, e17b8015aa (53133821480). An app’s page stays as it is while the list is read again, with everything that can be pressed turned off.
  - Install moves a little: it stands level with the top of the icon, and Remove below it, so that no button changes into another under the pointer.
  - The owner sees that together with Open (T3034). It is for desktop 92.
- 2027-01-01T12:03Z Joined with Open on branch kit/t3034-t3039-join, with Open off while the page is held. Stills of the page are made for one look at the place. Software's suite passes there on the Mac (334 tests).
- 2027-01-01T12:19Z Joined with the design of Open (T3034) on kit/t3034-t3039-join, and looked at in light and dark.
  - Install, Open and Update share one place beside the app's name. Remove… always stands below it, so it never comes up under the pointer where another button was.
  - Open is off, like the rest, while the page is read again.
  - Next it takes in desktop 91. It lands in 92 after the owner's answer on T3034.
- 2027-01-01T12:27Z The join with Open now holds desktop 91 too, head 666000423b on kit/t3034-t3039-join.
  - Types and Software's 342 tests pass on the Mac and on hosted runners for both processors (gh-53137710001, gh-53137720552).
  - The stills of Install, Update with Open and Downloading are the same as before. Not landed: it waits for the owner's yes.
- 2027-01-01T13:05Z Window check with real keys passed on both processors on kit/t3034-t3039-join at 9cb8b1b7aa (hosted trials 53141260380 arm64, 53141265774 x86_64), no FAIL or UNJUDGED, our compositor's Command keys included. It now also presses Open and Check for Updates by keyboard over fake answers (T3034). Earlier tries failed on the check's own new lines only: the button's name, where a tile says its status, and Return for Space.
