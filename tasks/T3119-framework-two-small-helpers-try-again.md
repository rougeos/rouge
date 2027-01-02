---
id: T3119
title: Framework: two small helpers, try again after a pause, and at most so many at once
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T22:05Z
parent: T3101
---

## Goal

The owner, 2027-01-01, on T3101: stay without Effect, and write the two small helpers.

Trying again after a pause is written by hand in 10 places, and doing only so many things at once in 6. Each copy has its own rules for stopping, and that is where faults were.

The list of the places is in T3101's research. The copies in the apps are changed by Apps, those in Kit by Kit, each where the behavior stays exactly as it is.

## Done when

- [ ] One helper for trying again after a growing pause, which stops when it is told to; the ten copies use it, or the reason why one does not is written down
- [ ] One helper for doing at most so many things at once, with what waits taken out when it is told to; the six copies use it, or the reason why not
- [x] Tests of both with a clock that the test moves, no real waiting
- [x] A change note for the authors of apps

## Log

- 2027-01-01T21:32Z started: Agent started: first the tests question, then the two helpers
- 2027-01-01T21:38Z Part 1 done: would Effect have made tests more certain. Of 28 checks that failed by chance or were repaired for timing since 12-15, none would have been prevented. A clock handed to the new helper gives us the useful part. Sent to the coordinator. Now the two helpers
- 2027-01-01T21:39Z Your question, whether Effect would have helped the tests: no for what has failed.
  - Of 28 checks that failed by chance or were repaired for timing since 2026-12-15, Effect would have prevented none. 11 came from the screen, 8 from other processes and files, 4 from Rust services and load, 3 from React, 2 from pauses of our own
  - Its clock and its stand-ins reach only code that is itself written in Effect
  - What is worth having of it comes with the helpers: a clock that a test moves, in place of waiting
- 2027-01-01T21:57Z Helpers written (retries, pause, atMost, a test clock) in the system package; seven retry copies in Kit and the desktop changed, each with its pauses as before; no concurrency copy is in Kit. System and notices tests pass on the Mac. Commit 24d6212240 on kit/t3119-helpers; a hosted Linux run of those tests is going
- 2027-01-01T21:59Z Hosted Linux run passed: system 795 of 796 (1 skipped), notices 63 of 63. Three test files that waited for real pauses went from 85 s to 54 s added together. The table of the apps' copies and one worked example of each helper are written for Apps. Nothing in apps/ is changed, so the first two points stay open for them
- 2027-01-01T21:59Z checked: Tests of both with a clock that the test moves, no real waiting
- 2027-01-01T21:59Z checked: A change note for the authors of apps
- 2027-01-01T22:05Z On a busy computer one new test failed: it gave an answer a fixed time. Every such wait is out of the tests written or changed (108034c826); they run 20 times, 8 at once, on a hosted runner (gh-53206698508)
