---
id: T2213
title: Desktop: what waits for a look on the image becomes a test of the image
status: in-progress
owner: t2213-image-looks
area: kit
created: 2026-12-27
updated: 2026-12-27T22:43Z
---

## Goal

Eleven of the desktop's tasks wait for somebody to look at the running image (T2202).

A look happens once; a line in the image's tests holds at every landing. The base system's coordinator asks for five of them as such lines, and for one pack for the times that need a real graphics card.

## Done when

- [ ] One pack for the test PC reads the four times of T1046, T590, T061 and T535 in a few minutes, writes one file and leaves the machine as it was
- [ ] Five looks are lines in the base's image tests, each seen red with something that breaks it: T2093, T661, T714, T361, T1016
- [ ] The tasks that waited for them are closed or say what was found

## Log

- 2026-12-27T21:45Z assigned: t2213-image-looks
- 2026-12-27T21:46Z started
- 2026-12-27T21:48Z Read for part A. The image on the test PC has the control socket, but its framework module is built without menus in surfaces of their own, so T535's frame cannot be read on the forty-second version. Plan sent to the coordinator.
- 2026-12-27T21:50Z The coordinator accepted the plan. The pack is being written, from the commit the image's desktop is built from (c8de522f), on kit/t2213-image-looks.
- 2026-12-27T21:54Z The pack is written (8b8ccac88, kit/t2213-image-looks, kit/tests/bench/looks). Its put-back after a cut at every step was seen to fail with a rename taken out. The whole pack is being tried under our compositor in hosted job gh-52177220371.
- 2026-12-27T22:19Z Part A: the pack is built and handed to the coordinator (branch head 30298e238c, hosted job gh-52179713324 passed). What needs root or the image itself was not tried anywhere: the first run on the test PC is that trial. Next: part B, the five image lines.
- 2026-12-27T22:26Z Part B: the five image lines are written on kit/t2213-image-lines, on base/joint-15's state, not run yet. Image test words only work on base/** branches; asked the coordinators how to run the groups.
- 2026-12-27T22:27Z Part B: the base's coordinator read the lines (one fault, fixed; head 0f3b96436) and named the way to run them: integrity.yml by hand on a kit/ branch, on the image of run 52173768770, which is still building. A branch with the breaks put in is ready (kit/t2213-image-lines-faults, e97880d81, never to merge). Waiting for that run.
- 2026-12-27T22:33Z Part A's pack is with the base's coordinator for one run on the test PC. Part B's five lines are read by the base and wait for the fifteenth's image; each has a branch with its fault put in.
- 2026-12-27T22:43Z Part A: the first run on the test PC found two faults in the pack (how it started apps; Files' starts, which its own unit takes over). Both repaired and rebuilt from the forty-fifth desktop's commit (kit/t2213-image-looks 494cae80e, hosted job gh-52182399781 passed). The repaired paths need a real user manager and are not tried before the next run there.
