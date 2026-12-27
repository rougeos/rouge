---
id: T522
title: Every app of ours holds about 50 MB less with the allocator's pools limited to two: measure, then set it for all
status: done
owner: t102-quick-look
area: kit
created: 2026-12-22
updated: 2026-12-24T03:02Z
---

## Goal

Found while building T486's first step. The C library's allocator keeps a pool of memory for each of a process's threads. In an app of ours that was 78 MB of a windowless process's 88 MB of private memory; with the pools limited to two (MALLOC_ARENA_MAX=2) the same process held 33 to 36 MB, and its frames were as quick (T486's figures, kit/docs/proposals/app-lifetime.md, section 2).

T486 sets the limit only for an app that runs without a window. The agent's finding: every app of ours would hold about 50 MB less private memory with it.

That is 50 MB an app on every machine, for one setting, so it is measured before anything else that only improves a brick.

To settle first, by measurement: the saving for an ordinary app with its window open (the canvas, Messages, the Tasks app), on the CPU painter and on a GPU; that frame times, scroll and start time do not move (the bench and the behaviour suite's timed checks); and where the setting goes: the launcher's one new start costs about 14 ms of a cold start, a unit file or the session's environment costs nothing.

## Done when

- [x] Measured: private memory with and without the limit for three ordinary apps, window open, with frame and start times beside them
- [x] If it holds: set for every app of ours where it costs no start time (the session's environment or the app's unit, agreed with the base system's coordinator), with a memory bound in a check
- [x] kit/docs/changes.md says so; read on a run; on main

## Log

- 2026-12-23T19:48Z assigned: t102-quick-look
- 2026-12-23T19:48Z started
- 2026-12-23T19:51Z The bench is written: kit/tests/bench/pools.py at 6b4a0cf4c on kit/t522-pools. A short trial of it runs (gh-51423579159, arm64)
  - Messages, the Tasks app and Files with their window open, and a small app that decodes pictures beside a list; with and without the limit, in turns
  - Told of each: private memory open and after scrolling, how much of it is in the pools, the start, and the frames while a list glides, the longest ones too
  - Read, not measured: the image starts every app through a small shell script before Node, so the setting there would cost no start. The launcher can then take it out of the app's environment, so that no program the app starts inherits it
  - A kept app's 61 MB, seen once on x86_64, did not come back in the job that looked for it (gh-51420374047): about 30 MB each time, on the new code and its base
- 2026-12-23T19:59Z The bench runs all four apps (gh-51424255226, arm64, one round, so a sign and not a result): 32 to 41 MB less private memory with two pools, and the frames alike
  - A find: on arm64 each pool holds almost exactly 2 MB, the size of a huge page, with 21 to 23 pools an app. So the cost may be a huge page a pool, and x86_64 may save less. The bench now counts huge pages, and can turn them off to tell the two apart
  - The full runs are going, six rounds in turns: gh-51425256223 (arm64) and gh-51425269448 (x86_64)
- 2026-12-23T20:02Z The kept app's 61 MB on x86_64 is explained, and it is not the pools (T486's work): the kernel counts a mapped file as the process's own until it is on the disk, so a module built just before adds 32 MB
  - The full runs that are going may have it in their first rounds. The bench now writes the module to the disk first, and tells what it counts of it, from the next run on
- 2026-12-23T20:19Z T522, first figures (nothing set). Two full runs from main, six rounds in turn, window open, 4 processors.
  - Limit of two pools against none:
  - arm64: private memory open falls by 32 to 39 MB (Messages 90.6 to 51.3, Tasks 142.3 to 110.0, Files 101.9 to 64.5, list with pictures 164.3 to 125.0).
  - x86_64: by 2 to 4 MB only (Messages 51.9 to 49.9, Tasks 110.2 to 107.4, Files 64.5 to 62.9, pictures 128.4 to 124.6).
  - Start: alike (within 1 ms on arm64). Frames: alike to the 99th percentile; of 37,000 frames one was over 25 ms, without the limit.
  - Why the two differ: huge pages. Each of the 22 pools takes a whole 2 MB page on arm64, where the C library asks for them. On x86_64 it does not, and a hosted runner's kernel gives them only to those that ask.
  - Our image's kernel has no line for this, so it should have the kernel's own default, "always" (read from the configuration, not looked at on a machine). Then x86_64 on our image would lose as arm64 does.
  - Now running: the same with "always" on both, and with the C library's huge pages off in place of the limit.
- 2026-12-23T20:39Z T522, the comparison is done: four arms, four rounds in turn, window open, CPU painter, hosted runners with 4 processors.
  - Private memory open, MB (Messages / Tasks / Files):
  - arm64, kernel "madvise" (gh-51429120979)
  - nothing set: 91.3 / 142.3 / 101.5
  - two pools: 51.9 / 108.7 / 65.0
  - the C library's huge pages off: 51.7 / 109.9 / 64.3
  - both: 49.6 / 108.8 / 62.6
  - arm64, kernel "always" (gh-51429226781)
  - nothing set: 95.0 / 148.8 / 106.0
  - two pools: 53.1 / 113.0 / 69.6
  - huge pages off: 55.3 / 113.3 / 68.5
  - both: 51.7 / 110.8 / 67.0
  - x86_64, kernel "always" (gh-51429216012)
  - nothing set: 56.5 / 112.9 / 68.4
  - two pools: 53.7 / 111.0 / 67.1
  - huge pages off: 55.6 / 113.4 / 68.9
  - both: 53.5 / 110.8 / 67.2
  - What it says:
  - The 34 to 42 MB are an arm64 matter. There the C library asks for huge pages itself, and each of 22 pools takes 2 MB.
  - I expected x86_64 to lose as much once the kernel gives huge pages to everyone. It does not: two pools save 1 to 3 MB there.
  - The kernel's "madvise" does not cure arm64: the first line above is with it and no limit.
  - "always" against "madvise" reads 3 to 7 MB an app more on both. Those are different runs, so take it as a sign.
  - Start: two pools cost nothing that shows (-5 to +5 ms, both signs). Huge pages off cost 4 to 21 ms on arm64.
  - Frames: alike in all arms to the 95th percentile. Over 25 ms: 2 frames of about 110,000, one with two pools and one with huge pages off.
- 2026-12-23T20:40Z Decided by the coordinator: a limit of two pools, set in the two launcher scripts before Node starts and taken out of Node's environment there. Files' second start of itself goes. A value someone has set stays. Next: that, its check, then the desktop's own program and the system helper.
- 2026-12-23T20:54Z The limit is set in both launcher scripts and taken out of the app's environment (kit/t522-pools, 6a7c05098). Tried on both architectures at 219a81c2c (hosted runs 51433767368 and 51433776686).
  - The new check passes: 1 pool beside the first, 33 to 35 MB private for a small app, and neither the app nor a program it starts has the variable.
  - Seen to fail: with the scripts setting nothing (15 or 16 pools; 60 to 62 MB on arm64), and with the launcher leaving the variable (the program has it).
  - The check's memory bound was too wide to catch that; it is 48 MB now, and at most 2 pools. Those bounds are not run yet.
  - lifetime, launches and start-failures pass. Not judged there: four cases of launches that need rights the runner lacks, and on x86_64 the part of lifetime that needs our compositor.
  - Now running: the desktop's own programs and the system helper, with t323's bench.
- 2026-12-23T21:07Z The desktop's own programs and the system helper are measured (hosted runs 51436745040 and 51436753831, four starts each way, the processor's painter). Private memory with nothing set, then with two pools:
  - The desktop's program: 141 to 97 MB on arm64, 77 to 76 on x86_64. It starts by the image's script, so it has the limit already.
  - The windows' painter: 37 to 23 MB, and 22 to 21.
  - The system helper, the larger of the two: 14.3 to 2.3 MB, and no change on x86_64. It did not get the limit, since the launcher takes it out; the system package gives it now, with a test seen to fail without it.
  - About 70 MB for the desktop on arm64, 2 on x86_64.
  - The branch has kit/joint-e0 and T663 merged in; the handing on to a second start is gone. Checks of the merge are running at 32a1f7440.
- 2026-12-23T21:28Z The merged branch is tried at 32a1f7440 (kit/joint-e0 and T663 in it; hosted runs 51438335747 arm64 and 51438353029 x86_64): launcher-pools passes with the tighter bounds (1 pool, 33 to 36 MB against 48), launches 192 with both of the odd names' checks for a kept app, lifetime 56, start-failures 29. Nothing failed.
  - Not judged there: four cases of launches that need rights the runner lacks, and lifetime with our compositor.
  - Files itself, opened on a folder whose name is not text, is not tried yet: my script gave it a home it does not take. Running again.
- 2026-12-23T22:05Z Files itself opens a folder whose name is not text, and shows what is in it, as it does for a plain name (hosted run 51447806939, x86_64, at 32a1f7440). Its first start with the folder on the command line; while it runs was not tried with Files, only with the test's own kept app.
- 2026-12-23T23:24Z The OS coordinator agrees to the two lines in the launcher scripts (#8597): nothing of the base reads them, and they land with the framework's next tree. The head to land is unchanged, 32a1f7440 of kit/t522-pools; its full run is the tree's.
- 2026-12-23T23:29Z Made again as one commit on today's main, because the old branch conflicted with it in 56 files: a28d07db8 of kit/t522-landing takes the place of 32a1f7440. Types and plain tests pass; this head has not run on Linux itself.
- 2026-12-24T01:09Z No work left here: the change is in the sixth joint tree (compared line by line, nothing missing) and waits for that tree's run and landing.
- 2026-12-24T02:26Z checked: Measured: private memory with and without the limit for three ordinary apps, window open, with frame and start times beside them
- 2026-12-24T02:26Z checked: If it holds: set for every app of ours where it costs no start time (the session's environment or the app's unit, agreed with the base system's coordinator), with a memory bound in a check
- 2026-12-24T02:26Z checked: kit/docs/changes.md says so; read on a run; on main
- 2026-12-24T02:26Z done
- 2026-12-24T02:52Z main's run 51491335384, behaviour-4 on arm64, went red on one line: launcher-pools.image.limited counted 3 pools under a limit of 2. The count is wrong, not the limit: under a limit of 5 the same run counted 5 beside the first, and 4 is the most there can be. The check took any memory that begins at a multiple of 64 MB for a pool. It now reads whether the pool's own books are there. Trials on both architectures run (kit/t522-pool-count).
- 2026-12-24T03:02Z The count is exact and on main in 1bebaac78: a pool is known by its own books, not by the address it begins at.
  - Ten runs in a row on arm64 and ten on x86_64 count 1, 1 and 4 every time (gh-51495367196, gh-51495374881). With the limit taken out of both scripts it counts 15 and fails on both.
  - The limit itself was right all along: an installed app holds 34 to 42 MB less on arm64.

## Result

On main in 593652fd5: two memory pools for every installed app, 34 to 42 MB less private memory for an app on arm64 and 1 to 3 on x86_64, no slower to start; kit run 51486420154 and desktop run 51480052883, read job by job (Linux arm64 and macOS). Whether huge pages should be asked for always is in the week's performance review.
