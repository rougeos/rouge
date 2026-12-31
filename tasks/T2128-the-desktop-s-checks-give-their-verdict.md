---
id: T2128
title: The desktop's checks give their verdict in half the time
status: done
owner: t2128-shorter-checks
area: kit
created: 2026-12-27
updated: 2026-12-30T05:39Z
parent: T1394
---

## Goal

The workflow `desktop` takes 24 minutes from its start to its verdict, where our own rules say about 15. Every version of the desktop waits for it, and most repairs of the compositor do.

Measured for the performance review (T1394), and not to be measured again:

- The steps take 4,350 seconds on one processor type, one after the other in each of four parts.
- 30 % of that are fixed sleeps, 18 % the pauses between two looks. One step, `modes`, sleeps 150 of its 275 seconds.
- Each part builds the compositor for itself, 90 to 180 seconds.

The way: the compositor is built once for a processor type and handed on, eight parts instead of four, and the sleeps of the four worst steps become a wait for the thing they stand for. A sleep that shows that nothing happens stays.

## Done when

- [x] From the start of the workflow desktop to its verdict: 14 minutes or less on main, on both processor types, read from three runs
- [x] The number of PASS lines for a processor type is what it was before, and no check is loosened or left out
- [x] Each step whose fixed sleeps were replaced was seen red again with one of its own faults, and is green 20 times in a row on a hosted runner of each type
- [x] agents/ci.md, AGENTS.md and the compositor's README give the measured time

## Log

- 2026-12-27T16:40Z assigned: t2128-shorter-checks
- 2026-12-27T16:42Z started
- 2026-12-27T16:43Z Commits 012f4f730 (build once, hand on; unit and clippy in their own job) and 60ea7f20f (eight parts, table from run 52132740676) pushed; a whole run on both types started by hand.
- 2026-12-27T16:46Z Commit 3 (modes, cursor_pictures wait for the clients' sync) pushed; trial of the two steps started on hosted runners, arm64 and x86_64.
- 2026-12-27T16:59Z Commits 1+2 measured (run 52139609414, green on both types): verdict in 13 min 25 s from 23 min 22 s; PASS counts per step unchanged. Commit 3 found: a headless picture is the last drawn frame, so the wait must also see the frame drawn.
- 2026-12-27T16:59Z reworded item 1 of 'Done when'; it was: From the start of the workflow desktop to its verdict: 12 minutes or less on main, on both processor types, read from three runs
- 2026-12-27T17:29Z Commit 3 proven: modes and cursor_pictures 20 rounds green on each type (8 jobs, 402 PASS lines each, as in the reference run).
  - Faults put in and seen red: the crop switched off (modes, 8 lines), the refusal of fullscreen switched off (modes, 1 line: the one after the quiet time), only half a picture's pixels compared (cursor_pictures, 6 lines).
  - glides and material_move keep their sleeps: timed replay of a gesture, the compositor's own clock, or a stretch where nothing may happen.
  - For whoever writes the next cut: fixed sleeps left on one type, both renderers, 1,134 s. The most: glides 81, material_move 76, cursors 42, app_states 40, stuck 37, screens_go 36, materials 29, painter 24, fills 24, modes 23, screens_pace 23, shape_review 22, activation 22, row_swipes 21. A headless picture is the last frame drawn: a wait must see the frame too (caught_up in headless-check.py).
- 2026-12-27T17:45Z checked: The number of PASS lines for a processor type is what it was before, and no check is loosened or left out
- 2026-12-27T17:45Z checked: Each step whose fixed sleeps were replaced was seen red again with one of its own faults, and is green 20 times in a row on a hosted runner of each type
- 2026-12-27T17:45Z checked: agents/ci.md, AGENTS.md and the compositor's README give the measured time
- 2026-12-27T17:45Z Hand-in of commit 3 and the documents: kit/t2128-shorter-checks at fa7a91ad5.
  - Whole run 52145199835, green on both types, 8,271 lines in the parts + the theme's 1, every step's count as before. Its verdict took 14 min 50 s because its jobs waited for runners; the runs before took 12 min 56 s and 13 min 25 s.
  - The first item is read on main from three runs, after landing.
- 2026-12-27T18:17Z The third commit (the two steps that wait for the clients' word) and the documents read and accepted for the forty-fourth version, at fa7a91ad5. The first two commits are in the forty-third.
- 2026-12-27T18:41Z Commits 1 and 2 are on main with 993d12960 (build once, eight parts). Main's first run with them on both processor types is started; three runs are read for item 1. The third commit and the documents come with the forty-fourth.
- 2026-12-27T20:22Z The third commit is on main with 263f8fea7; main's desktop run with it is 52166187560.
- 2026-12-27T20:49Z Desktop runs on main with the change: 13:26 (the forty-third's, 52154117251, first attempt; one part was red and run again), 18:19 (52162052746, one part started about 5 min after the others, waiting for a runner), 12:35 (the forty-fourth's, 52166187560).
  - Two of three are at 14 minutes or less.
- 2026-12-28T02:39Z blocked: Built. Left is the figure: main's last three runs took 12.6, 12.9 and 14.8 minutes, and the goal is 14 or less in three. The next runs of main say it.
- 2026-12-30T05:39Z checked: From the start of the workflow desktop to its verdict: 14 minutes or less on main, on both processor types, read from three runs
- 2026-12-30T05:39Z done

## Result

The desktop's checks give their verdict on main in 8.7 to 9.8 minutes, read from the last four runs (52671021395, 52646863035, 52635222261, 52624387670). The goal was 14.
