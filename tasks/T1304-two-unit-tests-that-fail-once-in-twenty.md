---
id: T1304
title: Two unit tests that fail once in twenty on a busy computer
status: in-progress
owner: t1304-flaky-tests
area: kit
created: 2026-12-24
updated: 2026-12-24T07:34Z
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
