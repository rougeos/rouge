---
id: T2672
title: Tests: whose turn it is among apps that wait, on a busy computer
status: done
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T14:39Z
---

## Goal

One test of the permissions service depends on how busy the computer is that runs it. It failed once, on 30 December, in the ARM image of main's run, and stopped that image. The service itself did right.

## Done when

- [x] The rule of whose turn it is is tested with fixed times, and no test judges an order that depends on the machine

## Log

- 2026-12-30T00:31Z started
- 2026-12-30T00:31Z The rule is a function of its own now, tested with fixed times, and the test with the real service no longer judges the order. 51 tests pass. In image 31. The stopped job of main's run is started again as it is.
- 2026-12-30T00:31Z checked: The rule of whose turn it is is tested with fixed times, and no test judges an order that depends on the machine
- 2026-12-30T01:39Z Finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392).
