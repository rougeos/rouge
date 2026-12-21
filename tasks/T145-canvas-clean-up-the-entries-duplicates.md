---
id: T145
title: Canvas: clean up the entries (duplicates, outdated pages, organization)
status: done
owner: reorganization agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
parent: T123
---

## Goal

The owner, 2026-12-18: "Have a agent perform a cleanup of the canvas. We have duplicate pages, and tons of pages with outdated UI. Remove what doesn't make sense anymore, and clean up the organization."

The canvas has about 140 entries from 30 files, grown one task at a time:
- compare entries whose question was answered long ago,
- entries showing a look that has since changed,
- the same thing shown in two places,
- and a sidebar whose groups follow the order things were built in.

## Done when

- [ ] Every entry read (its picture and its source) and classified: keep, merge into another, update to today's components, or remove;
  - the list with a reason for each, in the task's log or a file under build/, before anything is deleted
- [ ] Entries that carry a question the owner has not answered yet, or a comparison still open, are kept and marked as such; nothing the owner is waiting to look at disappears
- [ ] Duplicates merged, answered comparisons and dead pages removed (and code only they used), outdated pages updated or removed; the sidebar's groups and names follow one stated rule;
  - kit/docs/canvas.md says where a new entry goes
- [ ] The picture and behaviour checks that named removed entries are updated, not just deleted: a check that still guards something moves to a kept entry
- [ ] The workflow run read by the coordinator; landed on main in small stages between other work; the owner's canvas restarted and looked at by the coordinator

## Log

- 2026-12-18T05:23Z started
- 2026-12-18T05:32Z Step 1 done, nothing changed: all 145 entries on main (efa9872b) read and rendered (workflow pictures; remote snapshots of apps/canvas and apps/prototypes, 0 failed) and classified:
  - keep 71, open 13, hold 39 (in T127/T128/T133b/T135/T139/T141/T142 files), merge 3, update 5, remove 14. The list, the proposed five groups (Foundations, Components, Patterns, Prototypes, Lab) and their rule, and the stages are with the coordinator;
  - no deletion until its reply.
  - Findings: the canvas has no hidden setting (fixtures cannot be hidden); the two Performance entries are dead (their test/perf.mjs is gone); five compares were never put to the owner.
- 2026-12-18T05:33Z started
- 2026-12-18T05:35Z Stage 1 (removals) pushed: kit/t145-1 at 73c2c144, the 14 entries approved, checks.mjs's branch for the other control-size candidates and its scale-C exemption, the two 10,000-row demo screens out of the first-visit report lists (reported, never judged).
  - Workflow run and a remote typecheck under way.
- 2026-12-18T05:39Z Stage 1: a second commit on kit/t145-1 (45e370ae): apps/canvas/test/restart.py picked the removed 500-controls entry as its slow entry to zoom (it guards the state save during a zoom glide);
  - it now picks Icon twins, the slowest kept library entry (~0.5 s a snapshot).
  - Run 50233495370. Stage 2 (hidden entries) pushed as kit/t145-2 on top of stage 1 (e519be34): entry hidden setting, a Show hidden checkbox at the sidebar's foot, the control API lists hidden entries with hidden: true;
  - demo Button and Field (canvas-control.mjs fixtures, kept rather than retargeted: its checks are measured against them) and Corner outlines, Icons against resvg hidden.
  - Remote: typecheck clean, packages/canvas tests 13 pass (3 new).
- 2026-12-18T05:46Z Stage 3 (merges) pushed as kit/t145-3 (15f99317, 9a14354d; on stage 2): Icon twins in a toolbar into Icon twins, Radii into Corners, Type scale into Text.
  - Stage 4 (updates) pushed as kit/t145-4 (4344608b; on stage 3): Window corners without the 12 pt side (window-corner.mjs renamed to match, 3 PASS on remote at scale 2), Borderless button moved to Button.canvas.tsx, the template lists in today's rows.
  - Remote: typecheck clean on both; the changed entries snapshot with 0 failures and were looked at. Stage 1's run 50233495370: all arm64 jobs green except conformance, still running.
- 2026-12-18T05:50Z Stage 1 run 50233495370 on kit/t145-1 (45e370ae): 16 of 16 jobs green, x86_64 included.
  - Pictures against main's run 50233168470 (8b07100d: the same kit code but for kit-macros): 436 identical byte for byte, and the 36 missing are exactly the 9 removed component entries (2 appearances, 2 scales);
  - the 5 demo entries had no workflow pictures. All four stage branches (t145-1 to -4, stacked) merge cleanly with main at eedc5869.
  - Ready for the coordinator: stage 1 to land; stages 2 to 4 pushed, with their runs under way.
- 2026-12-18T05:54Z Stage 1 (the 14 removals) landed on main as 289af7ba; run 50233495370 on its branch read by the coordinator, 16 of 16 jobs; the landed files equal the tested ones.
  - Found on landing: the owner's open canvas listed the two deleted entry files as failed to load until it was restarted (a deleted entry file should leave the list, not fail);
  - restarted by the coordinator, 131 entries from 28 files, every file loaded; the fix goes with the stage that changes packages/canvas.
- 2026-12-18T06:07Z Stage 2 fix for the defect the stage 1 landing exposed (a deleted entry file reported failed under the running canvas): apps/canvas/src/entries.ts drops a file whose import fails and which no longer exists (no entries, no failure);
  - useEntries lets only the latest of overlapping list loads land. Tests: packages/canvas/test/entries.test.mjs (stale list with a deleted and a broken file: 14 pass on remote);
  - canvas-control.mjs deleted-file.alone and .with-a-change (delete a loaded file, and delete one while another entry file changes) pass on remote.
  - With the fix reverted the live checks pass too: on the Linux headless canvas the deletion's own event refreshes the list in time, so the owner's failure was not reproduced live;
  - the unit test reproduces the stale-list path the fix closes.
  - Stacked branches restacked by merges (squash landing of stage 1 conflicted in demo.canvas.tsx, resolved to stage 2's version); t145-2/-3/-4 merge cleanly with main at 77fef2d4.
- 2026-12-18T06:13Z Scale stage pushed as kit/t145-5 (4e559f70, on stage 4): SCALE is the 20/24/28 table itself;
  - CANDIDATES (A, C) and ScaleContext removed with their last users (Scale.canvas.tsx, checks.mjs, cap-centring.mjs, the components index); control ids size-<size>-<control>.
  - Remote, against stage 4 at scales 1 and 2: 142 of 142 pictures each; all byte-identical except the Control sizes entry's pair, whose heading drops 'B ·' and '(in use)';
  - the 39 controls' bounds in that entry's tree identical; checks.mjs all pass;
  - cap-centring 44 measured, 0 failures; typecheck clean. Stage 2's workflow run 50237411058 (be4787a0, after restacking on main) under way.
- 2026-12-18T06:26Z Stage 2's run 50237411058 failed one check on both arches: first-frame.entries could not press the rows of the two hidden Foundations entries (it switches by sidebar row, from the control API's list, which includes hidden ones).
  - Fixed on kit/t145-2 (0ff2afd0): first_frame.py turns Show hidden on from the sidebar's foot first. Remote: first_frame on Components/Foundations, 12 passed, 0 failed (the two hidden included).
  - Merged up the stack: t145-3 ac7e12f0, t145-4 dd8a2ddd, t145-5 c745fb8b; all four merge cleanly with main. New runs under way.
- 2026-12-18T06:44Z Stage 2 run 50239520071 on kit/t145-2 (0ff2afd0): passed (arm64 and macOS; the jobs that count).
  - Cause of the earlier failures (run 50237411058 for stage 2, and the stage 3 to 5 runs of 06:07, which carried the same commits): first-frame.entries pressed sidebar rows for the two new hidden entries, which have none unless Show hidden is on;
  - fixed by turning it on in first_frame.py. Stages 3 to 5 runs 50239967383, 50239970843, 50239975191 in progress; no further pushes until they are read.
- 2026-12-18T06:47Z Runs read, all passed (arm64 and macOS): stage 2 kit/t145-2 50239520071 (0ff2afd0), stage 3 kit/t145-3 50239967383 (ac7e12f0), stage 4 kit/t145-4 50239970843 (dd8a2ddd), scale stage kit/t145-5 50239975191 (c745fb8b).
  - Ready to land in that order. Stage 5 (regrouping) being prepared on kit/t145-6 from t145-5 with main merged (T135 step 2, T142, T147, T148, T150 now on main); not pushed until checked on the remote.
- 2026-12-18T07:01Z Stage 5 (regrouping) on kit/t145-6 (a4a866fd; on t145-5 with main merged, so T135 step 2, T142, T147, T148 and T150 are in).
  - 148 entries in six top-level groups, in this order whatever the folders' order (TOP_GROUPS in apps/canvas/src/entries.ts):
  - Foundations (Type, Color, Layout, Corners, Shadows, Focus, Icons, Motion), Components (one per component; 'Search field' split from Toolbar), Code examples (T148, as it is),
  - Patterns (Toolbar, Windows), Prototypes (Desktop, Files, Messages, Tasks), Lab (Fixtures, Canvas fakes, Template lists, Scrolling, Blur test, Materials).
  - Renamed: 'Marks on the accent (compare)', 'Text input: invalid and focused (compare)', 'Demo button' and 'Demo field' (fixtures), 'Text colors' (the tokens' text ladder).
  - The rule is under 'Where an entry goes' in apps/canvas/README.md.
  - Checks and docs that name entries or slugs follow (checks.mjs, corners-vs-reference, icons-vs-resvg, shadows-vs-browser, blur-scroll, blur_frames, canvas-control, docs).
  - Remote, on the [skip ci] commit before it: typecheck clean; packages/canvas unit tests 15 pass (one new: the top-level order);
  - snapshots.sh as CI runs it, exit 0, every check passing; canvas-control passes;
  - first-frame on Lab/Fixtures passes; the entries list read back in the order above.
  - Pushed once; workflow run under way.
- 2026-12-18T07:29Z Stage 5's run 50244706369 failed canvas.sidebar-scroll on both arches (main passes it).
  - Cause, reproduced on the remote: the regrouping put Foundations/Motion first, so a first start opened on 'Durations and curves', which plays on a timer, and its updates reached JavaScript during the sidebar flings.
  - Fix (kit/t145-6 a single new commit): Foundations' groups in a set order, Type to Motion (SUBGROUPS in entries.ts; README says so).
  - Remote, with the fix: sidebar-scroll passes twice, typecheck clean, entries unit tests 5 pass. Pushed once; run under way.
- 2026-12-18T07:44Z Stage 5 run 50248536660 on kit/t145-6 (3b414478): passed (arm64 and macOS; x86_64 was still running and does not decide). All five branches merge cleanly with main.
  - Ready to land in order: t145-2, -3, -4, -5, -6. Left: the held entries, when the coordinator says; then T123 stage 4d.
- 2026-12-18T07:44Z Stage 5 run 50248536660 on kit/t145-6 (3b414478): passed (arm64 and macOS). t145-2 to -5 merge cleanly with main (0ace2611);
  - t145-6 now conflicts in kit/apps/canvas/README.md only (main added "content" to the size row beside my edit of the group row; resolution: keep both).
  - Not merged yet, to spend one run instead of two: once stages 2 to 5 have landed, I merge main into t145-6 once and push.
  - Left after that: the held entries, when the coordinator says; then T123 stage 4d.
- 2026-12-18T07:46Z Combined branch kit/t145-all (33d60798, local until checked): origin/main eed802d2 with kit/t145-6 merged (stages 2, 3, 4, the scale cleanup and 5);
  - README conflict resolved keeping main's 'content' size and the group note; new entries placed: Gradients in Foundations/Color, macOS window shadows in Foundations/Shadows;
  - sidebar fade already in Components/Sidebar. No entry file is moved, renamed or deleted against main, so component-structure.test.mjs needs no change.
  - Behaviour parts and shards untouched. Remote check (pictures suite, structure test, first-frame, sidebar-scroll, canvas-control) under way.
- 2026-12-18T07:55Z kit/t145-all pushed once (e5cb2f0d), holding origin/main c244a7b0. Remote check of the same tree on eed802d2 (main's later changes touch no entry, group or slug): typecheck clean;
  - component-structure test 4 pass; packages/canvas unit tests 15 pass;
  - snapshots.sh exit 0, every check passing; first-frame.entries 104 passed 0 failed, popover and menu-under-pointer pass;
  - canvas.sidebar-scroll passes; canvas-control passes.
- 2026-12-18T08:16Z kit/t145-all run 50252131992 failed one behaviour part: canvas-pan (new on main with T159) opens 'Components/Focus/Focus ring' by name (apps/canvas/test/pan.py); now 'Foundations/Focus/Focus ring'.
  - A grep for every old group/title in the tree finds no other.
  - My remote check had not run the behaviour parts; running both behaviour shards on the remote now (patch over main 948e8727, with main merged in) before the one push.
- 2026-12-18T08:40Z kit/t145-all: main c8580417 merged (conflicts in pan.py, where main's Select page and my group are both kept, and checks.mjs, where main's new focus-ring rule is kept and the dead choices rule stays out).
  - New entries placed: 'Toolbar title: subtitle size (compare)' in Patterns/Toolbar; 'Text: inline runs' stays Components/Text;
  - the window animation page stays Prototypes/Windows (its check and bench open it by that name). Behaviour parts and shards are main's, untouched.
  - Final remote check of this tree under way (unit-pictures, behaviour shard 2, structure test, first-frame, sidebar-scroll, canvas-control);
  - the earlier remote run of both shards on the previous tree: shard 1 383 PASS, no FAIL.
- 2026-12-18T09:01Z kit/t145-all pushed once more at 57fcf6d9 (main 835a1249 merged; nothing under kit/ changed since the checked tree).
  - Run 50261911132. Remote, on the same tree over c8580417: snapshots.sh exit 0 (77 components, 31 prototypes, 9 tasks, 17 examples at both scales, 0 failed, every check passing);
  - npm test passes; component-structure 4 pass; behaviour shard 2 exit 0 (windows, inline-text, canvas-pan included);
  - first-frame.entries 107 passed; sidebar-scroll and canvas-control pass.
  - Note for the remote machine: /src/build/ci-logs is shared between runs, so a stage log read after a run can be another run's (a 'Control sizes: compare' failure there was from an older tree).
- 2026-12-18T09:18Z kit/t145-all run 50261911132 (57fcf6d9): passed, all 7 jobs (build, unit-pictures, conformance, behaviour-1, behaviour-2, the shard check). Ready to land as one commit.
  - Left: the held entries when the coordinator says; Shadow tokens with Shadows after landing; then T123 stage 4d.
- 2026-12-18T09:25Z Main moved after run 50261911132 (T161's toggles): kit/t145-all conflicted in Scale.canvas.tsx (props renamed).
  - Merged main f8dd5d57; kept my lines with isInitiallyChecked; the canvas's Show hidden checkbox now takes isChecked.
  - Remote over f8dd5d57: typecheck clean, structure test 4 pass, npm test pass, snapshots.sh exit 0, first-frame.entries 107 passed. Pushed 4d35f8cc; run 50265819592.
- 2026-12-18T09:42Z kit/t145-all run 50265819592 (4d35f8cc): passed, all 7 jobs. Ready to land as one commit.
- 2026-12-18T09:44Z Landed on main as 7342c06e (run 50265819592 read, 7 jobs green; the merged tree differed from the tested one in docs and task files only). The canvas was restarted with it.
- 2026-12-18T11:41Z done

## Result

Landed as 7342c06e: the canvas's entries cleaned up and regrouped in six groups; the rule is in the canvas's README.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.
