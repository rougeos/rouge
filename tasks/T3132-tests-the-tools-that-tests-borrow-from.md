---
id: T3132
title: Tests: the tools that tests borrow from each other get a place of their own
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T22:42Z
parent: T3120
---

## Goal

About 50 of our Python tests import their tools from another test: the launcher's, `painter.py`, `shell.py` and the app switcher's. A change to one test can break twenty others, and nobody looks for the desktop's test set-up in the launcher's test.

The shared parts move to `kit/tests/lib`. Nothing in what a test checks changes.

It is the first piece of the owner's list (T3120).

## Done when

- [ ] What about 50 tests import from other tests is in kit/tests/lib, and no test imports another test
- [ ] The same PASS, FAIL and UNJUDGED names in a whole run before and after, on both processors

## Log

- 2027-01-01T22:09Z started
- 2027-01-01T22:22Z Read the four files. painter.py's helpers are already in kit/tests/lib (it only passes them on), so those users are repointed; lib/sway.py and lib/desktop.py are new. One pair differs: shell.py's near (24 levels) and lib/pixels.near (3): both kept, the first as near_on_screen.
- 2027-01-01T22:42Z Moves done in four commits, not pushed yet. A run of desktop 95 as it is runs first on the branch (run 53208745137, both processors and macOS), to compare with; the moves are pushed after it ends.
