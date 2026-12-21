---
id: T009
title: Motion is opt-in: nothing fades or slides in by default
status: done
owner: motion agent
area: kit
created: 2026-12-16
updated: 2026-12-17T05:52Z
---

## Goal

The owner saw the Files and Messages content fade in ("I said I didn't want these kind of animations for now") and then decided: "Can we disable the 'default fade' behavior across the board? It should be opt-in, not opt-out."

The renderer's default fade and spring are turned off at the root.

## Done when

- [x] Reproduced on drawn frames; the cause stated.
- [x] The default turned off once, for every element, including those the renderer builds itself.
- [x] A check for every canvas entry: the first frame that shows it is its settled picture.
- [x] A list of what moved only by default and no longer does.
- [x] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T22:45Z started
- 2026-12-16T22:46Z Reproduced on drawn frames: on a switch to Files or Messages in the canvas, the whole stage fades in over about 22 frames (opacity 0.15 to 1.0).
  - Cause: the scroll bar's wrapper in the renderer takes the scroll area's transition, leaving the scroll area itself on the renderer's default fade.
  - A setting that makes presence opt-in is committed on a local branch of the renderer fork; the backend turns it on. Now measuring before/after with the new first-frame and settled checks.
- 2026-12-16T22:46Z checked: Reproduced on drawn frames; the cause stated.
- 2026-12-16T23:26Z Renderer setting committed on a local branch of the fork (not pushed): App::presence_opt_in, with a small test. Kit builds against it with an uncommitted local override.
  - Running the first-frame and settled checks on main's backend and on the fix, for before/after numbers.
- 2026-12-16T23:37Z Before (main's backend, wall-time samples): 25 of 75 canvas entries fade in on a switch (lists, tables, sidebars, threads and the canvas stage itself, as low as opacity 0.03 on the first frames, about 20 to 40 frames to settle);
  - popups and most prototype interactions were already still, except the context menu and filtering the Files table.
- 2026-12-17T00:01Z Renderer: a second default site found (elements mounted at rest kept the scene's own fade for their exit, so table rows and list items faded out after the fix); fixed in the same fork branch.
  - The renderer's own test could not be compiled here: compiling its test crate reached 14 GB and was killed; not retried (the limit is 8 GB). Rechecking kit with the fix.
- 2026-12-17T00:05Z Renderer commit a95c6675c on a local branch (default-still) of the fork, rebased on the new pin 848439235; not pushed.
- 2026-12-17T00:07Z checked: The default turned off once, for every element, including those the renderer builds itself.
- 2026-12-17T00:07Z checked: A check for every canvas entry: the first frame that shows it is its settled picture.
- 2026-12-17T00:07Z checked: A list of what moved only by default and no longer does.
- 2026-12-17T00:07Z After: first-frame.entries 75 of 75 pass (before: 50 of 75). settled.* 27 of 29 pass;
  - the two left (filtering the Files table, collapsing a sidebar group) show rows the renderer counts as moving while every sampled picture is the before or the settled one; the first also failed before.
  - Kit commits 3f39ae1 (fix) and 3604e95 (checks) on the work branch. Result reported; follow-up on the two.
- 2026-12-17T00:08Z agent reports: cause is the renderer's own scroll bar wrapper leaving the scroll area on the default fade; fix is a renderer setting (a95c6675c, off by default) that the backend turns on;
  - first-frame check 75 of 75 entries (was 50); two settled checks still fail (rows reported moving while drawn at rest), follow-up.
  - Renderer commit read by the orchestrator; waiting for the orchestrator's check with the switch change
- 2026-12-17T00:13Z Type check (tsc) clean, canvas package tests 10/10, kit-core tests 62/62: no follow-up commit needed.
  - The two remaining failures are real slides, not invisible: rows after a removed row slide about 20 frames on the list's growth spring (our backend used the renderer's default growth spec for lists).
  - Fix in the backend (lists' growth on no spring), no renderer change; rechecking.
  - Also found: the window snapshot does not follow changes in the headless session, so the picture half of the new checks is blind; the unsettled half caught everything.
- 2026-12-17T00:19Z Follow-up findings: the two remaining failures are real slides (about 56 pt over about 20 frames after collapsing a sidebar group; about 48 pt over about 25 frames when the Files filter removes rows).
  - The renderer marks the rows moving through their list's row stack.
  - Setting the lists' growth spring to none in the backend did not stop it (reverted); the source is elsewhere in the renderer's growth-stack code, not yet pinned.
  - Reported to the orchestrator before any renderer change. Commit 4b9c0a5: note that the window snapshot does not follow changes in the headless session.
- 2026-12-17T00:19Z Correction: the snapshot note is commit 041f8b3 (not 4b9c0a5).
- 2026-12-17T00:20Z agent: the two failing settled checks are real slides (rows below a collapsed sidebar group slide 56 pt over ~350 ms; rows surviving a Files search slide ~48 pt), from the renderer's growth-stack motion, not a fade;
  - also found that a headless window snapshot can return a stale picture after such a change. Orchestrator: go ahead on both, stale snapshot first
- 2026-12-17T00:34Z Correction to the snapshot finding: the snapshot is fine. The fault was in the new checks' own picture comparison (Pillow's getbbox looks at alpha only by default, so opaque pictures never differed).
  - Fixed in the checks (commit below); no other check in kit uses it. Rerunning the checks with pictures compared.
- 2026-12-17T00:46Z Row slides: cause found in the renderer's growth stack.
  - A removed row kept its space and closed it on a spring (a 0.15 s hold, then the closing glide), so the rows after it slid; this ignored that the row itself leaves at once under presence opt-in.
  - Change (fork, one commit on the current patched head): under presence opt-in, a removed row whose exit is instant gives its space back at once.
  - With it, all 29 settled checks and 75/75 first-frame entries pass, with pictures now compared.
- 2026-12-17T00:54Z Row slides fixed. Renderer: one local commit (e22d5f84f) on the current patched head, not pushed: under presence opt-in a removed growth-stack row whose exit is instant gives its space back at once.
  - Kit: frame-position checks added (edefb81).
  - Without the renderer change: settled 4 fail (sidebar.collapses, files.search-typing, files.search-typing-more, plus one more sample set) and landed.sidebar.collapses (24 frames off) and landed.files.search-filters (26 frames off) fail.
  - With it: settled 29/29, landed 4/4, first-frame 75/75.
- 2026-12-17T00:54Z Correction to the last entry: without the renderer change, 3 settled checks fail (sidebar.collapses, files.search-typing, files.search-typing-more), not 4; with the landed ones, 5 of 34 fail.
- 2026-12-17T00:55Z agent: the stale snapshot was a bug in the new check's picture comparison (fixed, a42d16e);
  - the row slides are fixed by a second renderer commit (a removed row gives its space back at once under opt-in presence), with new frame-position checks (edefb81): settled 29 of 29, landed 4 of 4. Orchestrator: renderer commit reviewed and pushed to the fork as 5ebad690c (tag pin-2026-12-16i);
  - queued behind the always-bounce and focus-ring check. The first part (opt-in presence, the switch) is on main as 5b7ab71..7b86494
- 2026-12-17T01:01Z first part landed on main (5b7ab71 opt-in presence in the backend, 07b821d first-frame and settled checks; pin a95c6675c); the canvas on the owner's Mac reopened from main.
  - The Mac's GPU painter's first frame is not verified by the orchestrator
- 2026-12-17T05:52Z checked: Checked by the orchestrator and on `main`.
- 2026-12-17T05:52Z done

## Result

On main since 2026-12-17 (a1c909e), in the canvas on the Mac after a rebuild (118 entries, every file loaded, no errors in its log).

Checked by the coordinator on Linux on the combined tree:
- components behaviour 409 PASS 0 FAIL, tasks behaviour 90 PASS, every picture, restart, switches;
- conformance 158 PASS, 1 FAIL (first-frame on two Menu entries, T067).

The three row-slide cases marked known in the settled checks now print FIXED; their marks come off in a follow-up by the components agent.
