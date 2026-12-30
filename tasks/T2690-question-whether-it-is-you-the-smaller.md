---
id: T2690
title: Question whether it is you: the smaller points of the last reading
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T04:19Z
parent: T2641
---

## Goal

The question whether it is you was read once more before it landed, by a reader who had not seen it. Nothing held it back. This task takes in the smaller points of that reading: where the keyboard goes back to in rarer cases, one rule for every place that shows an app's name, and checks that prove more than they do now.

The list is with the coordinator.

## Done when

- [ ] Each point of the list is repaired, or answered with a reason
- [ ] Each repair has a check that was seen red without it
- [ ] The checks named in the list tell the window beneath from the topmost one

## Log

- 2026-12-30T02:30Z started
- 2026-12-30T02:34Z Started in the worktree: reading the list and the code
- 2026-12-30T03:35Z Two commits on the branch: card keys and focus, and one rule for foreign names; node tests of both apps pass. Unit tests, build and steps follow
- 2026-12-30T04:07Z Green on a hosted runner: unit tests (774), clippy, the four steps on both renderers. desktop and kit runs started; checks without the repairs run on the Mac's Linux machine
- 2026-12-30T04:19Z A type error found by the kit run is fixed; kit run started again. Handing over to a fresh agent tonight; the note is in build/handoff-kit
