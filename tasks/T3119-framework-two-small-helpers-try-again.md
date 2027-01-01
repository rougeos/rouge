---
id: T3119
title: Framework: two small helpers, try again after a pause, and at most so many at once
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T21:39Z
parent: T3101
---

## Goal

The owner, 2027-01-01, on T3101: stay without Effect, and write the two small helpers.

Trying again after a pause is written by hand in 10 places, and doing only so many things at once in 6. Each copy has its own rules for stopping, and that is where faults were.

The list of the places is in T3101's research. The copies in the apps are changed by Apps, those in Kit by Kit, each where the behavior stays exactly as it is.

## Done when

- [ ] One helper for trying again after a growing pause, which stops when it is told to; the ten copies use it, or the reason why one does not is written down
- [ ] One helper for doing at most so many things at once, with what waits taken out when it is told to; the six copies use it, or the reason why not
- [ ] Tests of both with a clock that the test moves, no real waiting
- [ ] A change note for the authors of apps

## Log

- 2027-01-01T21:32Z started: Agent started: first the tests question, then the two helpers
- 2027-01-01T21:38Z Part 1 done: would Effect have made tests more certain. Of 28 checks that failed by chance or were repaired for timing since 12-15, none would have been prevented. A clock handed to the new helper gives us the useful part. Sent to the coordinator. Now the two helpers
- 2027-01-01T21:39Z Your question, whether Effect would have helped the tests: no for what has failed.
  - Of 28 checks that failed by chance or were repaired for timing since 2026-12-15, Effect would have prevented none. 11 came from the screen, 8 from other processes and files, 4 from Rust services and load, 3 from React, 2 from pauses of our own
  - Its clock and its stand-ins reach only code that is itself written in Effect
  - What is worth having of it comes with the helpers: a clock that a test moves, in place of waiting
