---
id: T270
title: Updates: a power cut just after staging blocks every later update
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T02:17Z
---

## Goal

A power cut within seconds of an update being staged must not leave a machine unable to update. Measured twice in a VM by the T261 agent on 2026-12-21 (bootc 1.17.6, composefs backend, main's image): after 'bootc switch' returned 0 and the power was cut, the next start shows loader/entries.staged/ on the EFI partition holding a 0-byte entry file and a temporary file beside it (the entry was renamed into place without being synced first, the same torn rename measured for our own boot pieces), and from then on 'bootc status', 'bootc switch' and 'bootc rollback' all fail with 'Parsing bls config: Missing version value'. The machine still starts its current image; updates and rollbacks are blocked until someone removes that folder by hand. Nothing of ours writes there. Fix on our side: at each start, before anything can stage an update, when nothing is staged (no /run/composefs/staged-deployment), remove a leftover loader/entries.staged; it is always an orphan then, since what was staged at a clean shutdown has been swapped in, and bootc itself has forgotten the rest.

## Done when

- [ ] A test: stage an update, cut the power within seconds, start: bootc status works, a new update stages and starts, a rollback works (seen failing without the fix)
- [ ] The tidy step is its own small script and unit, ordered before anything that stages; it removes only loader/entries.staged and its temporary files, only when nothing is staged, follows no link, and says what it removed
- [ ] Both outside readings, with the boot-pieces tool
- [ ] The owner is asked whether to raise the missing sync with bootc's project

## Log

- 2026-12-21T01:59Z started
- 2026-12-21T01:59Z Started (delegated from the OS coordinator, on branch base/esp-pieces as its own commit): read bootc 1.17.6's writers of loader/entries.staged, then a test seen failing (stage, cut, start: status, a new update, a rollback), then a small script and unit that remove a stale entries.staged at start
- 2026-12-21T01:59Z Coordinator: found by the T261 agent while testing its own tool; given to that agent as its own commit, script and unit on base/esp-pieces (its test needs it), to go to both outside readers with the boot-pieces tool. Placed in the plan under delivery (row 6): it breaks updates on a machine, so it does not wait
- 2026-12-21T02:17Z Test written first (os/tests/esp-pieces.py, U: stage, power cut within seconds, start; then bootc status, a new update, a rollback) and seen failing on images without the cleaner: U1-U3 FAIL, bootc status 'Missing version value'. bootc's writers of loader/entries.staged read in 1.17.6's source (staging, finalize, rollback, delete, update, the renaming of older UKIs); the cleaner (os/files/bootc/rouge-staged-entries, its unit ordered before every bootc unit at start, and 5 unit tests) written; images with it being built
