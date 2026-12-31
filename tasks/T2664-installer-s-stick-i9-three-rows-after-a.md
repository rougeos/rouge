---
id: T2664
title: Installer's stick, I9: three rows after a killed service are red on a hosted machine
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T14:39Z
parent: T2622
---

## Goal

On a hosted machine the whole test I9 is red on three rows, with image 29's own files: "killed: nothing left", "stopped: failed" and "stopped: nothing left". In image 29's full run the same test passed.

Find out which it is: the test's timing, or a fault of the installer's service after it was killed. Repair it where it is.

## Done when

- [x] The cause of the three red rows is shown, in the test or in the service
- [x] I9 passes three times in a row on a hosted machine, whole

## Log

- 2026-12-29T23:25Z started
- 2026-12-30T00:41Z Seen again on a hosted machine: the killed installation is still writing out its disk when the test looks. The test now waits for it to be gone, with an end; three runs started.
- 2026-12-30T01:06Z Cause shown and repaired in the test. I9 passed whole on three hosted machines started together. Ready for the coordinator to review.
- 2026-12-30T01:06Z checked: The cause of the three red rows is shown, in the test or in the service
- 2026-12-30T01:06Z checked: I9 passes three times in a row on a hosted machine, whole
- 2026-12-30T01:06Z The cause is known and the test is repaired: after a killed installation the disk is busy for some seconds, as its last write ends, and the test looked after five.
  - The test now waits for that, and still fails if anything stays. It passed whole on three machines at once.
  - The installer itself did nothing wrong. That a second try at once is refused without a good word is T2678.
  - It lands with image 31.
- 2026-12-30T01:39Z Finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392).
