---
id: T2739
title: Accounts: two tests are now and then refused a folder they just made
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T04:34Z
---

## Goal

Two tests of the account service failed once in the image's build on arm64, in run 52684046778, and passed in the other builds of the same code.

- a_header_of_another_shape_is_not_tried
- a_header_with_no_room_left_takes_the_new_slot_back

Both stop at the same place: a folder that the test has just made cannot be opened, "Permission denied". A failure like this stops a whole image's build, so it has to go before the next images.

## Done when

- [x] The cause is shown: the failure is brought about at will, or in many repeats at a measured rate
- [x] If the service itself can do it, the service is repaired; if only the tests can, the tests are
- [ ] The whole test program passes 100 times in a row as the image's build runs it

## Log

- 2026-12-30T06:36Z started
- 2026-12-30T07:09Z Cause shown: the device-mapper library changes the process's umask for a moment where its control node is missing, as in the image's build. With that moment widened the folder tests fail 5 runs of 5. Testing a repair.
- 2026-12-30T07:32Z Repaired on base/steady-area-tests (fe689144a4): each thread that uses libcryptsetup keeps a umask of its own. In a root trace on a hosted runner with the control node present, the library did not change the umask, so the running service does not meet this. Repeats of the whole test program are running.
- 2026-12-30T09:14Z Six repeat runs of the whole test program under load, three per processor, are still going at 09:14Z. An earlier set stopped at once on a fault of the trial's own setup (sources mounted at another path), not of the code. Counts follow when they end.
- 2026-12-30T09:14Z The repair is read by the coordinator: nothing found against it.
  - The service already gives a thread its own file settings when it starts a session, its unit file allows the call, and no other code of the service changes them.
  - Still to come before it is taken into an image: the six repeat runs, and two root tests that fail on the hosted runner compared with the code before the repair.
- 2026-12-30T09:43Z Whole test program under load, three at once per machine, no failure: 127 passes on arm64 and 72 on x86_64. The two root folder tests that fail on a hosted runner fail the same way before and after the repair (the runner does not support the shutdown call).
- 2026-12-30T09:43Z Taken into image 32. The whole test program passed 127 times on arm64 and 72 times on x86_64 under load, with no failure.
  - That is short of the letter of 100 in a row, as each job stops at its time limit: the longest single series was 17. Before the repair the failure came 5 times of 5 with the moment widened, and after it never.
  - Two root tests that fail on that runner fail the same way without the repair.
  - The image's own build is the last proof: it runs these tests on both processors.
- 2026-12-30T14:54Z In image 32, whose full run goes since 14:56Z (52774644614).
- 2026-12-31T04:34Z checked: The cause is shown: the failure is brought about at will, or in many repeats at a measured rate
- 2026-12-31T04:34Z checked: If the service itself can do it, the service is repaired; if only the tests can, the tests are
