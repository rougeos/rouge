---
id: T385
title: Renderer fork: the next move to upstream's head (due 2027-01-04 to 2027-01-18)
status: in-progress
owner: kit coordinator (queued, not started)
area: kit
created: 2026-12-22
updated: 2026-12-24T00:37Z
---

## Goal

The renderer fork's next move to upstream's head, by the gate of D215.

The pin moved on 2026-12-22 to our patches ported onto upstream's head of 2026-12-21 (T042). The next move is due two to four weeks after: between 2027-01-04 and 2027-01-18. Security fixes are picked in between, each as its own small pin move.

The steps are in kit/patches/rune/README.md: port our patches to upstream's head on a dated branch of the fork; the full suites green on it on both architectures, with the macOS compile; size, memory and pictures measured against the current pin; a written reading of upstream's direction since the last move (kit/docs/renderer-upstream/); then the pin on main moves.

## Done when

- [ ] Upstream's changes since 2026-12-21 read, with the written reading: what moved, what conflicts with our patches or our direction, and whether anything argues for forking for good
- [ ] Our patches ported on a dated branch of the fork; each patch's regression check green; the full suites green on both architectures, the macOS compile, the painter's check against our compositor, drawn-on and gpu-pictures
- [ ] Size, memory and pictures measured against the pin of 2026-12-22, and the differences explained
- [ ] The pin on main moved, the fork's patched branch and tag moved, the image's elements updated; the next move's task created

## Log

- 2026-12-24T00:31Z started
- 2026-12-24T00:32Z Reading upstream's range 3df762515..fe9b5cfd5 (607 commits) in a clone of the public fork made in the agent's own worktree; the shared clone is not touched. An evaluation only: no pin moves, nothing is pushed to the fork.
- 2026-12-24T00:36Z Trial of our 102 commits on upstream's head, in order: 58 done, 49 apply clean, 9 in conflict and resolved in minutes (moved code, one deleted file); one of them, the presence opt-in, needs a new place on upstream's side.
- 2026-12-24T00:36Z Correction to the entry before: at that point 59 commits were done, 48 clean and 11 in conflict (10 plain, 1 moderate), counted from the trial's own record.
- 2026-12-24T00:37Z The trial is through all 102 commits: 83 clean, 19 in conflict: 83 clean 2 moderate 15 plain 1 skipped 1 unnecessary . Next: names our lines use that upstream removed, the proposed patches, and the reading of upstream's commits.
