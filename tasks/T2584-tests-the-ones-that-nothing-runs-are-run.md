---
id: T2584
title: Tests: the ones that nothing runs are run, and two pages match the workflows
status: done
owner: unrun-tests
area: os
created: 2026-12-29
updated: 2026-12-29T18:24Z
---

## Goal

Three tests of our own tools are run by nothing: that of the tool which removes old folders, that of the watch over outside readers, and that of our source plugin for Rust packages. The weekly review (T1389) found them.

Two sentences of os/docs/ci.md do not match the workflows, and os/README.md lacks six tests and two pages.

This takes over what is left of T428.

## Done when

- [x] Each of the three runs when its code changes, and was seen red once
- [x] The two sentences and the rows of os/README.md are right; the number of jobs is taken from a real full run
- [x] T428's other leftover, the preparation of a test machine written three times, has a task or is done

## Log

- 2026-12-29T10:39Z started
- 2026-12-29T11:12Z Local commit ready: the three test files run in workflows, each seen red with a planted fault and green on Linux; the two pages match the workflows.
- 2026-12-29T11:12Z T428 leftover done: one script prepares the test machine for the three workflows; not yet run on a hosted runner.
- 2026-12-29T11:15Z Written and read: the tests that nothing ran now run in the hosted runs, and the three test workflows prepare their machine with one script. It goes with image 27.
- 2026-12-29T12:55Z Its work is in image 27, whose full run is building now. No agent is at work on it until that run is read.
- 2026-12-29T13:52Z started
- 2026-12-29T13:59Z service-check sources now reads the services' install and link lines, so a path missing from a list shows in seconds; committed locally, not pushed.
- 2026-12-29T15:39Z Built and in image 28, whose full run is going. A test that started a program still being written was found on the way and repaired. It closes when that image is on main.
- 2026-12-29T17:19Z Finished and in image 28, whose second full run is in its tests. It closes when that image is on main.
- 2026-12-29T18:24Z checked: Each of the three runs when its code changes, and was seen red once
- 2026-12-29T18:24Z checked: The two sentences and the rows of os/README.md are right; the number of jobs is taken from a real full run
- 2026-12-29T18:24Z checked: T428's other leftover, the preparation of a test machine written three times, has a task or is done
- 2026-12-29T18:24Z Each point is shown by image 28's green run (52568480452) or by the code on main (5388602ded).
- 2026-12-29T18:24Z done
