---
id: T1304
title: Two unit tests that fail once in twenty on a busy computer
status: queued
owner: unassigned
area: kit
created: 2026-12-24
updated: 2026-12-24T07:19Z
---

## Goal

Two unit tests failed once each in the repeats of T1247, on computers with 2 and 4 processors that did other work beside them. A test that fails once in twenty stops a landing that is right.

- kit-core: a_folder_is_held_open_no_longer_than_its_choice_stands, 1 of 20 (gh-51528247165).
- packages/apps: 'a press while a crashed app is still there', 1 of 21 with 2 processors (gh-51528286398).

## Done when

- [ ] The cause of each is shown, and is said to be in the test or in the code
- [ ] Each passes 100 times in a row on 2 processors with other work beside it, and still fails when its own fault is put back
