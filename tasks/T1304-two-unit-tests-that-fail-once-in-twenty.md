---
id: T1304
title: Two unit tests that fail once in twenty on a busy computer
status: in-progress
owner: t1304-flaky-tests
area: kit
created: 2026-12-24
updated: 2026-12-24T08:26Z
---

## Goal

Two unit tests failed once each in the repeats of T1247, on computers with 2 and 4 processors that did other work beside them. A test that fails once in twenty stops a landing that is right.

- kit-core: a_folder_is_held_open_no_longer_than_its_choice_stands, 1 of 20 (gh-51528247165).
- packages/apps: 'a press while a crashed app is still there', 1 of 21 with 2 processors (gh-51528286398).

## Done when

- [ ] The cause of each is shown, and is said to be in the test or in the code
- [ ] Each passes 100 times in a row on 2 processors with other work beside it, and still fails when its own fault is put back

## Log

- 2026-12-24T07:33Z assigned: t1304-flaky-tests
- 2026-12-24T07:34Z started
- 2026-12-24T07:34Z Started on kit/t1304-flaky-tests from 39eec92f5; reading the two failed hosted jobs' logs.
- 2026-12-24T08:23Z Causes found.
  - kit-core: the test's fault. Its libc pipe is inherited by children that other tests start; old code red twice under load (gh-51537438064, stopped at 45 min).
  - crashed app: the code's fault. A dying app whose first thread has let go its memory is read as unreadable, not as dying, and the press is refused. A /proc probe saw that state in 21 of 40 crashes.
- 2026-12-24T08:23Z Both causes read by the coordinator, and both repairs agreed.
  - The folder test: a fault of the test. Shells that other tests start inherit the pipe it asks.
  - The crashed app: a fault of the product. While a crashed app's memory is let go, its process cannot be read for a moment. The press that came then was refused, where it should wait for the name and start the app again. Nothing is sent to that process, before or after the repair.
  - Asked for: the bound of that wait when a program stays in that state, words that do not call it a crash, and old and new code by count on both processor types.
- 2026-12-24T08:26Z Repair on kit/t1304-flaky-tests (main merged).
  - The dying rule, with 'unreadable and first thread's memory gone', is in launch::is_dying, with unit cases; the folder test asks its own descriptor.
  - Hosted runs started: kit-core on both processors, packages/apps old and new on both.
