---
id: T3025
title: Renderer upstream: evaluate 1,702 commits ahead of Dec 21 base for Jan rebase
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T21:46Z
parent: T385
priority: high
---

## Goal

Evaluate upstream Rune (currently 1,702 commits ahead of our Dec 21 base 3df762515, with 1,095 new commits since the Dec 23/27 reading fe9b5cfd5) ahead of the planned Jan 4–18 rebase window (T385, D215).

Owner (2027-01-01): "Other thing to look into again: whether it's going to be time to rebase rune."

- Write a fresh upstream reading in kit/docs/renderer-upstream/2027-01-01.md covering what moved since fe9b5cfd5: major architectural changes, performance/stability improvements, fixes we want, any security fixes needing immediate pickup, and whether the Dec 22 tree rewrite (#11520) and long-list regression (#12344) have settled.
- Dry-run replaying our current rougeos/rune patched commits (and any pending patches in kit/patches/rune/proposed/) onto upstream HEAD in a throwaway clone to measure real conflict/compile cost (nothing pushed, pin does not move).
- Check whether any D215 fork-for-good tripwires were crossed, and post a clear go/wait recommendation for T385 to the owner.

## Choice

You asked whether it is time to move to the renderer's newest version. Not yet for the switch itself; but the work for it can begin on 4 January.

What is good: upstream has cleared its long list of faults, and its new core has been nearly quiet since 29 December. We would gain menus that work by press, drag and release, and smoother text fields.

What is not: switching between two long lists is still 15 to 35% slower than today. We measured it ourselves, on both processors. That is less than a thousandth of a second each time, so you would hardly see it, but it is the wrong direction.

What it costs: of our 197 changes, 108 fit untouched, 68 need small work and 14 must be written anew. That is about 60 to 90 hours of agents, beside the other work. Every week we wait adds to it.

My pick: do the work from 4 January on a side branch, and switch only once long lists are as fast as today in our own apps, and all checks are green. If they are still slower on 18 January, I come back to you with the figures.

1. Begin on 4 January; switch only when lists are as fast as today (my pick)
2. Begin on 4 January; switch when the checks are green, even if lists are a little slower
3. Wait, and look again on 18 January

## Answer

- 2027-01-01T21:45Z wrote: Are they actively working on lists? If not, begin today, and maybe find solutions for lists after you re-apply our patches.

## Done when

- [x] Fresh reading kit/docs/renderer-upstream/2027-01-01.md written covering the 1,095 commits since fe9b5cfd5 (stability of #11520, #12344, security fixes, and benefits/risks)
- [x] Dry-run cherry-pick / conflict & compile assessment of our fork patches against upstream HEAD completed (read-only, no pin move)
- [x] Clear recommendation on timing (rebase on Jan 4 vs wait vs permanent fork considerations) posted for the owner on T385 / this task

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
- 2027-01-01T12:10Z t3025-measure: switching and page figures are in for arm64 (gh-53133999609) and x86_64 (gh-53134005315); the typing case is being rerun after a fault in the program (gh: arm64 and x86_64 started).
- 2027-01-01T12:31Z t3025-measure: done. A small headless program of our own, without our patches, 8 rounds a version on hosted arm64 and x86_64: switching between two long lists is slower on 1 January's head than on our base.
  - The frame of the switch: +15% (arm64) and +19% (x86_64); with a layout read and a focus move on switch, +29% and +35%. With the two frames after it: +21% to +34%.
  - A plain page of 300 elements swapped: +19% and +23%. Typing one letter beside a full list: no difference.
  - The 27 December repair took little off the switch's frame (2 to 4%); paint costs more on 1 January than on 27 December.
  - Rounds of one version differ by 3% at most. Runs: switch gh-53133999609, gh-53134005315; typing gh-53136502796, gh-53136508631.
- 2027-01-01T12:32Z checked: Fresh reading kit/docs/renderer-upstream/2027-01-01.md written covering the 1,095 commits since fe9b5cfd5 (stability of #11520, #12344, security fixes, and benefits/risks)
- 2027-01-01T12:32Z checked: Dry-run cherry-pick / conflict & compile assessment of our fork patches against upstream HEAD completed (read-only, no pin move)
- 2027-01-01T12:32Z asked: You asked whether it is time to move to the renderer's newest version. Not yet for the switch itself; but the work for it can begin on 4 January. What is good: upstream has cleared its long list of faults, and its new core has been nearly quiet since 29 December. We would gain menus that work by press, drag and release, and smoother text fields. What is not: switching between two long lists is still 15 to 35% slower than today. We measured it ourselves, on both processors. That is less than a thousandth of a second each time, so you would hardly see it, but it is the wrong direction. What it costs: of our 197 changes, 108 fit untouched, 68 need small work and 14 must be written anew. That is about 60 to 90 hours of agents, beside the other work. Every week we wait adds to it. My pick: do the work from 4 January on a side branch, and switch only once long lists are as fast as today in our own apps, and all checks are green. If they are still slower on 18 January, I come back to you with the figures. (1: Begin on 4 January; switch only when lists are as fast as today (my pick); 2: Begin on 4 January; switch when the checks are green, even if lists are a little slower; 3: Wait, and look again on 18 January)
- 2027-01-01T12:32Z checked: Clear recommendation on timing (rebase on Jan 4 vs wait vs permanent fork considerations) posted for the owner on T385 / this task
- 2027-01-01T12:32Z The recommendation is with the owner: begin the port on 4 January on a branch, move the pin only once long lists are as fast as today. The reading holds the measurement and the trial's figures (kit/upstream-reading-0101, 9284261871) and lands with desktop 92
- 2027-01-01T19:30Z priority: high
- 2027-01-01T21:45Z answered: Are they actively working on lists? If not, begin today, and maybe find solutions for lists after you re-apply our patches.
- 2027-01-01T21:46Z Your question, whether upstream is working on lists: no, looked at on 2027-01-01.
  - No open report and no open proposal is about the speed of lists, of 3 proposals open in all
  - The report on slower long lists was closed on 27 December with a partial repair. Of what came since, one change touches the same place: a part of a window that is kept is no longer built anew because something elsewhere goes away
  - So the move begins today, and lists are looked into once our changes are applied, as you said. The pin still moves only when everything is green and lists are measured
- 2027-01-01T21:46Z done

## Result

Upstream is not working on the speed of lists, so the move begins today, by the owner's answer. The work is a task of its own. The reading, the trial of our 197 changes and the measurement are in kit/docs/renderer-upstream/2027-01-01.md.
