---
id: T2213
title: Desktop: what waits for a look on the image becomes a test of the image
status: done
owner: t2213-image-looks
area: kit
created: 2026-12-27
updated: 2026-12-28T04:57Z
---

## Goal

Eleven of the desktop's tasks wait for somebody to look at the running image (T2202).

A look happens once; a line in the image's tests holds at every landing. The base system's coordinator asks for five of them as such lines, and for one pack for the times that need a real graphics card.

## Done when

- [x] One pack for the test PC reads the four times of T1046, T590, T061 and T535 in a few minutes, writes one file and leaves the machine as it was
- [x] Five looks are lines in the base's image tests, each seen red with something that breaks it: T2093, T661, T714, T361, T1016
- [x] The tasks that waited for them are closed or say what was found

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
- 2026-12-27T22:51Z Part B: the image tests are running on the image of run 52173768770 (green): the lines in run 52183896598, the breaks in run 52183899363.
- 2026-12-27T23:09Z Part B, first runs on the image (52183896598, breaks 52183899363):
  - T361 passes, and is red with the wrong scale at the end. T1016 passes, and is red with a broken PNG. Both done.
  - T714 was the check's fault: its client asks twice, and the second call met the answering helper as it left. One call now.
  - T661 was the check's fault: the image's Flatpak also needs a grant for the sandbox to reach the app.
  - T2093's pictures were cut beside the file's name, so all looked alike; the whole window now, and the pictures are kept.
  - Second runs: 52186020726, and 52186023538 with the breaks.
- 2026-12-27T23:25Z Part B done: all five image tests pass, and each was seen red with its break in (runs 52186020726, 52186023538, 52183896598, 52183899363). Head 39218efdb on kit/t2213-image-lines, with base/joint-15 merged in (not run again after the merge). It waits for the base's sixteenth joint branch. Left: the line in test-hooks.test.mjs, once the element's menu feature is on main.
- 2026-12-27T23:25Z checked: Five looks are lines in the base's image tests, each seen red with something that breaks it: T2093, T661, T714, T361, T1016
- 2026-12-27T23:33Z checked: The tasks that waited for them are closed or say what was found
- 2026-12-27T23:33Z Accepted, with the head 39218efdb for the base's sixteenth. The five tasks: T2093, T661 and T1016 are closed; T361 and T714 have their look on the image, and what is left of each is back in the queue.
  - Left here: the pack's second run on the test computer, and the line about the module's features once the base has them on main.
- 2026-12-28T01:13Z blocked: Waiting on the base, nothing to do meanwhile: the pack's second run on the test PC, and overlay-surfaces landing on main (then the line in test-hooks.test.mjs).
- 2026-12-28T03:50Z checked: One pack for the test PC reads the four times of T1046, T590, T061 and T535 in a few minutes, writes one file and leaves the machine as it was
- 2026-12-28T03:50Z The pack's second run on the test computer, whole: one file, the machine left as it was. T590 is closed by it; T061, T535 and T1046 say what was found. Left: the line in test-hooks.test.mjs.
- 2026-12-28T04:57Z done

## Result

Closed with the fiftieth (fe2995bd9), which brings the last piece: a check builds the image's native module with the features the image uses.

- One pack reads the four times on the test computer in a few minutes and leaves the machine as it was.
- Five looks at the image are lines in the base's image tests, each seen red with something that breaks it.
