---
id: T3067
title: Task Manager: an app picked just after its start stays picked
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T03:49Z
parent: T506
---

## Goal

Seen on the M1 Air with image 40, 3 times of 3: an app is started and picked in Task Manager within its first seconds, while its CPU still shows “—”. A moment later the row is no longer picked, Quit and Force Quit are gray, and nothing says why. Picked again, all works. Nothing wrong can be quit by it.

The selection is held against the processes that the row had when it was pressed. While an app starts, what is known of its processes still changes, and the selection is let go.

## Done when

- [x] An app picked while it is starting stays picked as long as it is the same run of that app, and Force Quit asks about it; a test fails before the repair
- [x] A run that ended, or a copy that came or went, still lets the selection go as today, and the window says so where the person had picked something
- [ ] Seen on the M1 Air with the same check

## Log

- 2027-01-01T14:27Z Started: reading the selection code and the Air's log; branch kit/t3067-picked from kit/joint-92.
- 2027-01-01T14:31Z Cause, from the code: one Flatpak launch has two units, and the desktop leaves the sandbox's out until it has read it once, so the launch's units grow about a second after it starts and the pick was let go. A pick made before any launch was known failed the same way. Fixed on kit/t3067-picked with tests that failed first; Task Manager's 41 tests pass on the Mac. Linux runs next.
- 2027-01-01T14:36Z Linux, arm64 and x86_64 (runs 53152208589 and 53152214956, head 2aed69dfe0): types, 41 tests and the build pass; the window part passes all but task-manager.unavailable, which is red the same way on kit/joint-92 without this change (run 53152508049).
  - Left as before: nothing is said when the whole app has gone from the list, or after the person's own Quit or Force Quit.
- 2027-01-01T14:36Z checked: An app picked while it is starting stays picked as long as it is the same run of that app, and Force Quit asks about it; a test fails before the repair
- 2027-01-01T14:36Z checked: A run that ended, or a copy that came or went, still lets the selection go as today, and the window says so where the person had picked something
- 2027-01-01T14:36Z Read and accepted by the coordinator for desktop 93: kit/t3067-picked, 2aed69dfe0. Nothing is said when the whole app has left the list; that is right, there is nothing to pick again.
  - The check task-manager.unavailable is red in the single hosted job, on desktop 92 without this change too, and green in Kit’s whole runs. Kit’s run of 93 decides.
- 2027-01-01T16:54Z On the M1 Air with image 41, which does not have the repair, the pick was kept: pressed 2.5 s after the window, with no CPU figure yet, and in ten quick tries after it. So the fault of image 40 (3 of 3) comes only at times, and a green try on desktop 93 alone will not prove the repair; the six tests do.
- 2027-01-01T17:54Z Seen once more, this time in a virtual machine with image 42 (x86_64, 53173267963): the first pick after the start was let go silently, and the second stayed. So it is no matter of the M1 Air, and desktop 93 can be tried against it there.
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797), which comes with image 43. To be seen there.
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797). It is looked at once on image 43, then closed
- 2027-01-01T19:31Z Seen once more on the M1 Air with image 42, which does not have the repair yet: the first app picked after Task Manager's start is dropped. It is in desktop 93, so image 43 must show it right
- 2027-01-01T23:56Z Image 43, x86_64 VM: right, 15 of 15. An app picked 1.9 to 2.6 s after its start stays picked and Force Quit asks (gh-53212182709). The M1 Air item is not seen.
- 2027-01-02T03:49Z On the build of 53219419430, x86_64 VM (gh-53242212504): what is picked just after a start stays picked and can be force quit, 10 of 10 (5 new Notes, 5 new Task Manager). In one of the five the rows re-sorted under the pointer before the press, which then picked Files; that pick stayed.
