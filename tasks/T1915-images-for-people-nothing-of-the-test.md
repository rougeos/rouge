---
id: T1915
title: Images for people: nothing of the test session, checked before the desktop goes in
status: done
owner: t1888-crashes
area: os
created: 2026-12-27
updated: 2026-12-27T18:37Z
---

## Goal

When the desktop first goes into an image for people, nothing of the test session goes with it, and a check says so.

Today no image for people carries the desktop at all: the list of what they must not carry names it. That line goes on the day the desktop is let in, so the check has to be there before.

## Done when

- [x] The test session's element is on the list of what an image for people must not carry
- [x] The image job looks in the finished image: no unit, script or drop-in starts the compositor with a test option, and a made-up fault turns it red

## Log

- 2026-12-27T07:18Z assigned: t1888-crashes
- 2026-12-27T07:18Z Starts now, on top of the tenth joint branch, by the author of the crash check.
- 2026-12-27T07:18Z started
- 2026-12-27T07:21Z Check written: the test elements and paths are in product-absent, and the lint job reads each product image for test options; self-test passes locally; a branch run is under way.
- 2026-12-27T07:22Z Read by the coordinator: the list and the check are accepted; its first run on real images is under way. The person's parts and the test's share one element today; their separation is a task of its own.
- 2026-12-27T08:19Z Run 52074425955 green; both product images pass the new check. File counts added since, not yet pushed; tried on the real product image's files.
- 2026-12-27T08:22Z Run 52074425955 is green: both product images, the standard one and the Nvidia one, carry no path of the list and no test option.
  - The check also says how many units, environment files and scripts it read, and fails when it finds none to read (739, 1 and 209 on the real image). Read, and merged into the eleventh joint branch.
- 2026-12-27T10:02Z blocked: Done and accepted; it waits for the eleventh joint branch to land on main (the coordinator's). The two builds of the compositor wait for Kit's T1995.
- 2026-12-27T11:34Z The eleventh joint branch's full run started at 11:34Z on 022977caf (run 52102315716).
- 2026-12-27T14:12Z checked: The test session's element is on the list of what an image for people must not carry
- 2026-12-27T14:12Z checked: The image job looks in the finished image: no unit, script or drop-in starts the compositor with a test option, and a made-up fault turns it red
- 2026-12-27T14:12Z On main since 14:00Z with the eleventh joint branch (90c7e62ba). Left here: the compositor's two builds, with Kit's T1995.
- 2026-12-27T14:16Z The two builds of the compositor are pushed with the forty-first pin on base/desktop-41: people's without the checks' hooks, the TEST image's with them, and both stripped programs read in the run. A full run is under way.
- 2026-12-27T15:46Z blocked: On main. The two builds of the compositor (one for people, one with the test options) come with the desktop's forty-first version, whose full run is going (52126700999).
- 2026-12-27T16:12Z Run 52126700999 read for the two builds: the stripped compositor for people holds no test option or variable, the test build is refused for seven options and six names, both product images pass. Its one red, G20, is a race in the test, repaired in the twelfth joint branch.
- 2026-12-27T18:37Z done

## Result

Lands with the thirteenth joint branch. Its full run, 52138384319, is green: 63 jobs, 407 tests, 402 passed and 5 that only record. An image for people gets the compositor without the test options, and the image job reads that in the finished program.
