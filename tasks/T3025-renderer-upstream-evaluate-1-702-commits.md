---
id: T3025
title: Renderer upstream: evaluate 1,702 commits ahead of Dec 21 base for Jan rebase
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T11:23Z
parent: T385
---

## Goal

Evaluate upstream Rune (currently 1,702 commits ahead of our Dec 21 base 3df762515, with 1,095 new commits since the Dec 23/27 reading fe9b5cfd5) ahead of the planned Jan 4–18 rebase window (T385, D215).

Owner (2027-01-01): "Other thing to look into again: whether it's going to be time to rebase rune."

- Write a fresh upstream reading in kit/docs/renderer-upstream/2027-01-01.md covering what moved since fe9b5cfd5: major architectural changes, performance/stability improvements, fixes we want, any security fixes needing immediate pickup, and whether the Dec 22 tree rewrite (#11520) and long-list regression (#12344) have settled.
- Dry-run replaying our current rougeos/rune patched commits (and any pending patches in kit/patches/rune/proposed/) onto upstream HEAD in a throwaway clone to measure real conflict/compile cost (nothing pushed, pin does not move).
- Check whether any D215 fork-for-good tripwires were crossed, and post a clear go/wait recommendation for T385 to the owner.

## Done when

- [ ] Fresh reading kit/docs/renderer-upstream/2027-01-01.md written covering the 1,095 commits since fe9b5cfd5 (stability of #11520, #12344, security fixes, and benefits/risks)
- [ ] Dry-run cherry-pick / conflict & compile assessment of our fork patches against upstream HEAD completed (read-only, no pin move)
- [ ] Clear recommendation on timing (rebase on Jan 4 vs wait vs permanent fork considerations) posted for the owner on T385 / this task

## Log

- 2027-01-01T10:14Z Begun, as two pieces at the same time: a reading of what upstream changed since 27 December, and our own changes replayed on its newest version in a copy that is thrown away. Nothing is pushed and the pin does not move. The coordinator joins both into one recommendation.
- 2027-01-01T10:14Z t3025-reading: reading begun. Upstream's head as read is d76f10546 (2027-01-01), 1,095 commits past fe9b5cfd5, 606 of them called fixes.
- 2027-01-01T10:15Z t3025-dry-run: begun; replaying our patches on upstream's newest version in a throwaway clone, nothing pushed
- 2027-01-01T10:23Z t3025-reading: the reading is written, kit/docs/renderer-upstream/2027-01-01.md on kit/upstream-reading-0101 (a6908cf8f4, no run). All 475 repairs in code we may compile read by subject, about twenty changes opened; the rest only sorted.
  - Upstream's proposed repairs of 24-27 December are all merged; the tree's storage was last repaired on 29 December; the long-list report was closed with a partial repair and no new figure. Our zoom view uses methods upstream removed.
  - Advice to the coordinator: move in the window from 4 January if the long-list measurement holds. Nothing was compiled or run.
- 2027-01-01T10:24Z The reading is done and read by the coordinator (kit/upstream-reading-0101, a6908cf8f4). Upstream's backlog is cleared, and its new tree has been quiet since 29 December. What is open is whether long lists are slower in the new version; the dry run is to measure it. The recommendation waits for that.
- 2027-01-01T10:28Z t3025-dry-run: replayed 197 commits of ours on upstream's head of 1 January: 113 apply untouched, 84 conflict; now type-checking our backend against that head
- 2027-01-01T10:44Z t3025-dry-run: done. 197 commits of ours: 113 applied by git, 84 conflict; by judgment 67 or so small, 14 to be written anew (mostly scroll physics, which upstream now has its own version of), 7 likely needless. Our backend against the untouched head: 163 type errors, about 132 from our own additions missing. No patched tree compiled, no behaviour checks. Table in build/rune-dry-0101/REPORT.md
- 2027-01-01T10:45Z The dry run is done and read by the coordinator, on upstream's version of 1 January.
  - Of our 197 changes, 108 apply, 68 need small work, 14 must be written anew and 7 are probably needless. On 24 December we had 102, and 83 applied. Nine of the 14 are one family: upstream has made its own way to set how scrolling feels.
  - The work of the move is guessed at 60 to 90 hours of agents. Nothing was compiled with our changes.
  - Long lists, the last open condition, are measured next, on the plain old and new versions.
- 2027-01-01T10:45Z t3025-measure: begun. Read the upstream report; writing a small headless program of our own to time switching between long lists on 3df762515, fe9b5cfd5 and d76f10546, on hosted arm64 and x86_64.
- 2027-01-01T10:48Z t3025-measure: program written (build/rune-measure-0101); first trial started on hosted arm64 (gh-53127732159) and x86_64.
- 2027-01-01T11:23Z t3025-measure: first arm64 run (gh-53128578219) builds and runs all three versions; two gaps in the program (no typing, no second layout pass on a switch), fixed; full runs started on arm64 (gh-53131456466) and x86_64.
