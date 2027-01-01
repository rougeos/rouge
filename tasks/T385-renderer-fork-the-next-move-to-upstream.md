---
id: T385
title: Renderer fork: the next move to upstream's head (due 2027-01-04 to 2027-01-18)
status: in-progress
owner: kit coordinator (queued, not started)
area: kit
created: 2026-12-22
updated: 2027-01-01T10:13Z
blocked: Starts on 4 January 2027, as the owner chose. A security repair of upstream's before that is taken alone, at once.
---

## Goal

The renderer fork's next move to upstream's head, by the gate of D215.

The pin moved on 2026-12-22 to our patches ported onto upstream's head of 2026-12-21 (T042). The next move is due two to four weeks after: between 2027-01-04 and 2027-01-18. Security fixes are picked in between, each as its own small pin move.

The steps are in kit/patches/rune/README.md: port our patches to upstream's head on a dated branch of the fork; the full suites green on it on both architectures, with the macOS compile; size, memory and pictures measured against the current pin; a written reading of upstream's direction since the last move (kit/docs/renderer-upstream/); then the pin on main moves.

## Choice

You asked for a check on moving our UI framework to the newest version of the renderer it is built on. An agent read what changed and tried our own changes on it. Nothing was compiled or run yet.

What changed: 607 changes in three days, four in five of them for speed. One of them replaced the heart of the renderer, a day and a half before the version we would take. At least five repairs of it followed, one for a crash, the last six hours before that version.

What we would gain: probably less work for each key typed in a full window, and close to twenty small repairs, such as copy and paste on our desktop and shortcuts on a French keyboard. None of them repairs a fault we know of. No security repair is missing from ours.

What it would cost: 83 of our 102 changes fit untouched, 15 need a few lines, 1 is no longer needed and 3 need real thought. Most of the work is in testing everything again, and it would run into two large updates of ours that are about to land.

My recommendation is to wait for the date we had planned, 4 to 18 January. The new heart will have had two weeks of use by then, and our own updates will be in. If a security repair comes before that, we take that one alone, at once.

When should we move?

1. In January as planned, 4 to 18 January; security repairs at once
2. Now, before anything else
3. In January, but take the small repairs for copy and paste and the French keyboard now

Lean: 1

## Answer

- 2026-12-25T07:35Z option 1: In January as planned, 4 to 18 January; security repairs at once; At some point we'll probably fork and do our own thing, optimized for our own needs. For for now I think it still makes sense to track their work. We'll rebase in Jan then. (Said in the chat with the Kit coordinator, 2026-12-24, who wrote it down here.)

## Done when

- [x] Upstream's changes since 2026-12-21 read, with the written reading: what moved, what conflicts with our patches or our direction, and whether anything argues for forking for good
- [ ] Our patches ported on a dated branch of the fork; each patch's regression check green; the full suites green on both architectures, the macOS compile, the painter's check against our compositor, drawn-on and gpu-pictures
- [ ] Size, memory and pictures measured against the pin of 2026-12-22, and the differences explained
- [ ] The pin on main moved, the fork's patched branch and tag moved, the image's elements updated; the next move's task created

## Log

- 2026-12-24T00:31Z started
- 2026-12-24T00:32Z Reading upstream's range 3df762515..fe9b5cfd5 (607 commits) in a clone of the public fork made in the agent's own worktree; the shared clone is not touched. An evaluation only: no pin moves, nothing is pushed to the fork.
- 2026-12-24T00:36Z Trial of our 102 commits on upstream's head, in order: 58 done, 49 apply clean, 9 in conflict and resolved in minutes (moved code, one deleted file); one of them, the presence opt-in, needs a new place on upstream's side.
- 2026-12-24T00:36Z Correction to the entry before: at that point 59 commits were done, 48 clean and 11 in conflict (10 plain, 1 moderate), counted from the trial's own record.
- 2026-12-24T00:37Z The trial is through all 102 commits: 83 clean, 19 in conflict: 83 clean 2 moderate 15 plain 1 skipped 1 unnecessary . Next: names our lines use that upstream removed, the proposed patches, and the reading of upstream's commits.
- 2026-12-24T00:45Z Beyond the conflicts: 6 of the 83 clean commits still name something upstream removed (d90008b29, 0b73208a2, 3fb709536, da108480a, 1ce1ecc76, ebdc7cf04), and upstream's new light tier for elements with no motion of their own fades them out by its own default, past our presence opt-in. Both from reading. Next: upstream's commits that touch what we use.
- 2026-12-24T00:51Z Ten patches wait on branches for the fork. On our line moved to upstream's head: 4 apply as they are (emoji-sharper-downscale, icons-fitted-at-scale-1, overlay-wayland-surface, wayland-ping-hook), 1 applies three-way (layer-surface-accessor), 5 conflict (voiceover-list-rows-macos, virtual-row-places-in-slots, backdrop-blur-behind-layers, leaving-keeps-its-place, unseen-exit-has-ink-by-now). The three files in proposed/ on main are stale: two are already in the base or on the fork, one patches a folder upstream deleted.
- 2026-12-24T01:09Z The reading is written: kit/docs/renderer-upstream/2026-12-24.md on kit/upstream-2026-12-24, dcfc4a623 (signed, pushed, no run). Ready for the coordinator.
  - It recommends: do not move now, move at the planned date (2027-01-04 to 01-18), pick nothing now.
  - Trial of our 102 commits on upstream's head fe9b5cfd5: 83 clean, 15 plain conflicts, 2 that needed thought, 1 skipped (121f0ad14), 1 no longer needed (d81113d7d).
  - Beyond the conflicts, nine commits would not compile yet, six of them among the clean ones. All from reading: nothing was built or run.
  - No security repair to pick now. No tripwire of D215 was crossed.
- 2026-12-24T01:12Z checked: Upstream's changes since 2026-12-21 read, with the written reading: what moved, what conflicts with our patches or our direction, and whether anything argues for forking for good
- 2026-12-24T01:12Z The reading is on main: kit/docs/renderer-upstream/2026-12-24.md. The coordinator read it whole and agrees with its recommendation. The question is with the owner.
- 2026-12-24T01:12Z asked: You asked for a check on moving our UI framework to the newest version of the renderer it is built on. An agent read what changed and tried our own changes on it. Nothing was compiled or run yet. What changed: 607 changes in three days, four in five of them for speed. One of them replaced the heart of the renderer, a day and a half before the version we would take. At least five repairs of it followed, one for a crash, the last six hours before that version. What we would gain: probably less work for each key typed in a full window, and close to twenty small repairs, such as copy and paste on our desktop and shortcuts on a French keyboard. None of them repairs a fault we know of. No security repair is missing from ours. What it would cost: 83 of our 102 changes fit untouched, 15 need a few lines, 1 is no longer needed and 3 need real thought. Most of the work is in testing everything again, and it would run into two large updates of ours that are about to land. My recommendation is to wait for the date we had planned, 4 to 18 January. The new heart will have had two weeks of use by then, and our own updates will be in. If a security repair comes before that, we take that one alone, at once. When should we move? (1: In January as planned, 4 to 18 January; security repairs at once; 2: Now, before anything else; 3: In January, but take the small repairs for copy and paste and the French keyboard now)
- 2026-12-24T01:22Z To be done with the move: build the Metal libraries that match the new shaders and check the first start on a Mac (T465 has the command and the check).
- 2026-12-25T07:35Z The owner answered in the coordinator's chat, 2026-12-24:
  - "At some point we'll probably fork and do our own thing, optimized for our own needs. For for now I think it still makes sense to track their work. We'll rebase in Jan then."
  - So it is the first choice: the move is made between 4 and 18 January 2027, and a security repair is taken at once if one comes before. A fork of our own is expected at some point; when is the owner's to say. Both are written in D215's record.
- 2026-12-25T07:35Z unblocked
- 2026-12-25T07:35Z blocked: Starts on 4 January 2027, as the owner chose. A security repair of upstream's before that is taken alone, at once.
- 2026-12-25T07:35Z answered: option 1 (In January as planned, 4 to 18 January; security repairs at once); At some point we'll probably fork and do our own thing, optimized for our own needs. For for now I think it still makes sense to track their work. We'll rebase in Jan then. (Said in the chat with the Kit coordinator, 2026-12-24, who wrote it down here.)
- 2026-12-25T07:35Z blocked: Starts on 4 January 2027, as the owner chose. A security repair of upstream's before that is taken alone, at once.
- 2026-12-27T04:26Z The owner asked in the chat, 2026-12-27: "How has rune moved these past few days? Evaluate whether it's time for a new rebase."
  - Read again: upstream's main line has not moved since the reading of the 24th. Its head is still fe9b5cfd5 of 2026-12-23, 23:24 UTC.
  - What grew is its list of faults: 301 new reports and 112 proposed repairs since then, none merged. 168 of the reports come from one account.
  - One report (#12344) measures the new tree 23 to 40 % slower when switching between long lists. That is one user's measurement; we have not repeated it.
  - Answer: not now. The window of 4 to 18 January stays, and only once the backlog is merged and has been quiet for some days. T1950 looks for the few reports that touch code we run today.
- 2026-12-28T09:13Z For the renderer to lay a live window out before drawing it (T2309): a height that follows the content shows the new content at the old size for two committed frames on Linux (gh-52261189617) and one on macOS (gh-52260052491).
- 2027-01-01T10:13Z The owner, 2027-01-01: "Other thing to look into again: whether it's going to be time to rebase rune." Checked upstream: 1,702 commits ahead of our Dec 21 base (3df762515), including 1,095 new commits since the Dec 27 reading (fe9b5cfd5). Queued fresh reading and dry-run evaluation ahead of the Jan 4 window.
