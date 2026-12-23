---
id: T200
title: Retire the single-thread variant kept for comparison
status: queued
owner: coordinator
area: kit
created: 2026-12-18
updated: 2026-12-23T19:35Z
parent: T123
---

## Goal

Since the thread model was decided (D76: the interface on its own thread, the app's JavaScript on a worker), the single-thread variant has been kept 'for comparison':
- a branch in launch.mjs,
- the --single flag of the cli,
- run_on_thread in the node host,
- a conformance test (`single`),
- and a patch on our renderer fork ('single-context variant').

No app uses it. Since 4d2b81f31 the conformance suite runs its test, so it costs time in each full run, and the patch has to be carried through each port of the renderer.

It goes with the next port to upstream's head (D215), whose notes already say that the patch is probably not needed.

Retire it: remove the variant from kit and the patch from the fork, and record it as a refinement of D76. The coordinator decides and writes the record; the fork change is the coordinator's commit.

## Done when

- [ ] The variant's code, flag, test row and docs are gone from kit, with a workflow run read
- [ ] The fork no longer carries the patch; kit's pin moved to a tagged commit; the Mac module rebuilt and the canvas reopened
- [ ] D76 has a refinement section saying the comparison variant was retired, and why

## Log

- 2026-12-18T18:12Z assigned: coordinator
- 2026-12-23T19:35Z reworded the goal; it was:
  - Since the thread model was decided (D76: the interface on its own thread, the app's JavaScript on a worker), the single-thread variant has been kept 'for comparison':
  - a branch in launch.mjs,
  - the --single flag of the cli,
  - run_on_thread in the node host,
  - a conformance test that no CI shard runs,
  - and a patch on our renderer fork ('single-context variant').
  - Nothing uses it, it is not tested, and the fork patch is carried through every weekly rebase.
  - Retire it: remove the variant from kit and the patch from the fork, and record it as a refinement of D76. The coordinator decides and writes the record; the fork change is the coordinator's commit.
