---
id: T145
title: Canvas: clean up the entries (duplicates, outdated pages, organization)
status: in-progress
owner: reorganization agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:13Z
parent: T123
---

## Goal

The owner, 2026-12-18: "Have a agent perform a cleanup of the canvas. We have duplicate pages, and tons of pages with outdated UI. Remove what doesn't make sense anymore, and clean up the organization." The canvas has about 140 entries from 30 files, grown one task at a time: compare entries whose question was answered long ago, entries showing a look that has since changed, the same thing shown in two places, and a sidebar whose groups follow the order things were built in.

## Done when

- [ ] Every entry read (its picture and its source) and classified: keep, merge into another, update to today's components, or remove; the list with a reason for each, in the task's log or a file under build/, before anything is deleted
- [ ] Entries that carry a question the owner has not answered yet, or a comparison still open, are kept and marked as such; nothing the owner is waiting to look at disappears
- [ ] Duplicates merged, answered comparisons and dead pages removed (and code only they used), outdated pages updated or removed; the sidebar's groups and names follow one stated rule; kit/docs/canvas.md says where a new entry goes
- [ ] The picture and behaviour checks that named removed entries are updated, not just deleted: a check that still guards something moves to a kept entry
- [ ] The workflow run read by the coordinator; landed on main in small stages between other work; the owner's canvas restarted and looked at by the coordinator

## Log

- 2026-12-18T05:23Z started
- 2026-12-18T05:32Z Step 1 done, nothing changed: all 145 entries on main (efa9872b) read and rendered (workflow pictures; remote snapshots of apps/canvas and apps/prototypes, 0 failed) and classified: keep 71, open 13, hold 39 (in T127/T128/T133b/T135/T139/T141/T142 files), merge 3, update 5, remove 14. The list, the proposed five groups (Foundations, Components, Patterns, Prototypes, Lab) and their rule, and the stages are with the coordinator; no deletion until its reply. Findings: the canvas has no hidden setting (fixtures cannot be hidden); the two Performance entries are dead (their test/perf.mjs is gone); five compares were never put to the owner.
- 2026-12-18T05:33Z started
- 2026-12-18T05:35Z Stage 1 (removals) pushed: kit/t145-1 at 73c2c144, the 14 entries approved, checks.mjs's branch for the other control-size candidates and its scale-C exemption, the two 10,000-row demo screens out of the first-visit report lists (reported, never judged). Workflow run and a remote typecheck under way.
- 2026-12-18T05:39Z Stage 1: a second commit on kit/t145-1 (45e370ae): apps/canvas/test/restart.py picked the removed 500-controls entry as its slow entry to zoom (it guards the state save during a zoom glide); it now picks Icon twins, the slowest kept library entry (~0.5 s a snapshot). Run 50233495370. Stage 2 (hidden entries) pushed as kit/t145-2 on top of stage 1 (e519be34): entry hidden setting, a Show hidden checkbox at the sidebar's foot, the control API lists hidden entries with hidden: true; demo Button and Field (canvas-control.mjs fixtures, kept rather than retargeted: its checks are measured against them) and Corner outlines, Icons against resvg hidden. Remote: typecheck clean, packages/canvas tests 13 pass (3 new).
- 2026-12-18T05:46Z Stage 3 (merges) pushed as kit/t145-3 (15f99317, 9a14354d; on stage 2): Icon twins in a toolbar into Icon twins, Radii into Corners, Type scale into Text. Stage 4 (updates) pushed as kit/t145-4 (4344608b; on stage 3): Window corners without the 12 pt side (window-corner.mjs renamed to match, 3 PASS on remote at scale 2), Borderless button moved to Button.canvas.tsx, the template lists in today's rows. Remote: typecheck clean on both; the changed entries snapshot with 0 failures and were looked at. Stage 1's run 50233495370: all arm64 jobs green except conformance, still running.
- 2026-12-18T05:50Z Stage 1 run 50233495370 on kit/t145-1 (45e370ae): 16 of 16 jobs green, x86_64 included. Pictures against main's run 50233168470 (8b07100d: the same kit code but for kit-macros): 436 identical byte for byte, and the 36 missing are exactly the 9 removed component entries (2 appearances, 2 scales); the 5 demo entries had no workflow pictures. All four stage branches (t145-1 to -4, stacked) merge cleanly with main at eedc5869. Ready for the coordinator: stage 1 to land; stages 2 to 4 pushed, with their runs under way.
- 2026-12-18T05:54Z Stage 1 (the 14 removals) landed on main as 289af7ba; run 50233495370 on its branch read by the coordinator, 16 of 16 jobs; the landed files equal the tested ones. Found on landing: the owner's open canvas listed the two deleted entry files as failed to load until it was restarted (a deleted entry file should leave the list, not fail); restarted by the coordinator, 131 entries from 28 files, every file loaded; the fix goes with the stage that changes packages/canvas.
- 2026-12-18T06:07Z Stage 2 fix for the defect the stage 1 landing exposed (a deleted entry file reported failed under the running canvas): apps/canvas/src/entries.ts drops a file whose import fails and which no longer exists (no entries, no failure); useEntries lets only the latest of overlapping list loads land. Tests: packages/canvas/test/entries.test.mjs (stale list with a deleted and a broken file: 14 pass on remote); canvas-control.mjs deleted-file.alone and .with-a-change (delete a loaded file, and delete one while another entry file changes) pass on remote. With the fix reverted the live checks pass too: on the Linux headless canvas the deletion's own event refreshes the list in time, so the owner's failure was not reproduced live; the unit test reproduces the stale-list path the fix closes. Stacked branches restacked by merges (squash landing of stage 1 conflicted in demo.canvas.tsx, resolved to stage 2's version); t145-2/-3/-4 merge cleanly with main at 77fef2d4.
- 2026-12-18T06:13Z Scale stage pushed as kit/t145-5 (4e559f70, on stage 4): SCALE is the 20/24/28 table itself; CANDIDATES (A, C) and ScaleContext removed with their last users (Scale.canvas.tsx, checks.mjs, cap-centring.mjs, the components index); control ids size-<size>-<control>. Remote, against stage 4 at scales 1 and 2: 142 of 142 pictures each; all byte-identical except the Control sizes entry's pair, whose heading drops 'B ·' and '(in use)'; the 39 controls' bounds in that entry's tree identical; checks.mjs all pass; cap-centring 44 measured, 0 failures; typecheck clean. Stage 2's workflow run 50237411058 (be4787a0, after restacking on main) under way.
