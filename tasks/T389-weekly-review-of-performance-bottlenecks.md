---
id: T389
title: Weekly review of performance bottlenecks, the desktop part: the build system and the product (first one)
status: done
owner: performance review agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:17Z
---

## Goal

The desktop part's first weekly review of performance bottlenecks (a standing duty of a coordinator; the owner, 2026-12-17:

"once a while (at least once a week), start subagents to review the performance bottlenecks. Both of the build system, and the product itself. We want continuous improvements of all our system."

Two places are measured, not guessed.

The build system:
- how long a change of the framework or the compositor waits for its verdict (queue, build, each check), from the step times of recent runs, green ones included;
- what is built or checked that need not be, what the caches hold and miss, what queues behind the organization's job limit.

The product itself:
- the start of an app (process to first frame), frames while scrolling a long list and during a window animation, input delay, memory of an app and of a shell piece;
- on Linux through the framework's own benches and inspect interface; nothing is measured on the owner's own Mac but off-screen renders.

The review changes nothing. It ends in a ranked list of cuts, each with its measurement and an estimate of the gain; the coordinator decides which become tasks.

## Done when

- [x] What was measured is written down, with the figures and how each was taken (a review that finds nothing says what it measured).
- [x] A ranked list of cuts for the build system and for the product, each with its measurement, its cost and its expected gain.
- [x] The cuts worth doing are tasks on the board, placed in the plan by the coordinator.

## Log

- 2026-12-22T03:26Z started
- 2026-12-22T03:30Z Fault found while reading runs (not a speed matter, reported at once): since T375 landed (e182ebcf), kit runs on main skip conformance (arm64) and unit-pictures (arm64), the reference architecture's conformance, unit tests and pictures.
  - Seen on main's runs 50946963709, 50950629507 and 50960673664: 17 or 16 jobs, the arm64 matrix shown as one skipped job; main's 50938803430, before T375, had them.
  - Cause: test-arm64 in kit.yml has needs: build-arm64 and no if:, so its implicit success() sees the skipped plan job (plan is skipped on main) and skips. The x86_64 tests and the arm64 behaviour shards carry an explicit if: !cancelled() and run.
  - Branch runs are not affected (plan runs there). The desktop workflow is not affected.
- 2026-12-22T03:34Z Build system, first figures (kit: 40 runs 00:12 to 03:17Z, 18 complete for the verdict; desktop: 40 runs, 25 with all four parts; jobs and steps read in 7 GraphQL calls):
  - kit verdict (push to last arm64 result): median 18.1 min, worst 34.9 (17.4 min waiting for runners at 00:49Z). Build arm64 4.5 min median (11.4 at a pin move), then four test jobs of 10 to 13 min each: conformance 12.8, behaviour-1 12.5, unit-pictures 12.3, behaviour-2 11.4, behaviour-3 10.3. The last arm64 job was conformance 8 times, behaviour-1 7, unit-pictures 2.
  - drift from kit/docs/ci.md: unit-pictures is 12.3 min against the table's 1m33-2m48 plus 2m29-3m08; the pictures stage is now about 10 min, 7.5 of it the prototypes' snapshots (scale 1 and 2). Conformance 12.8 against 9m15-10m16.
  - desktop verdict: median 7.1 min, worst 16.4 (queue); each part 6.2 to 6.7 min, of which about 1.6 min is its own build (four builds a run).
  - kit spent 2397 job-minutes in the window: x86_64 1067 (45%), arm64 1235, macOS 82. 689 job-minutes went to failed runs (4 of t042-rebase), where x86_64 failed exactly as arm64 every time.
- 2026-12-22T03:46Z Product, the demo on Linux (remote machine, main at 156b67c6, tests/bench/bench.sh cpu and shipped painters, 131 s):
  - start to first frame: wall 62 ms median (41 to 73), CPU 84 ms (cpu painter); 64 ms and 98 ms shipped. Reference, spec 02 section 10.24 (2026-12-15): 53 to 73 ms. Unchanged.
  - memory at 800x600: 156 MB PSS (cpu painter), 186 MB shipped; each further app 85 to 89 MB. Reference: 121 MB, further 79 to 85 MB (same method, another machine).
  - idle: 0.07% CPU but 38 wake-ups a second, against 2.6 to 4 in the reference. The cause, read in the code: the busy watchdog (kit-busy, crates/backend-rune/src/busy.rs) sleeps 20 ms in a loop whatever the state, 50 wake-ups a second when nothing runs.
  - one-row change in 1,000 rows: 7.3 ms write to frame (ref 5 to 17); 200 keys typed, none lost.
  - Waiting since 03:41Z for a remote slot (both held by other agents) for the canvas-control timing the coordinator asked for; going on with the report meanwhile.
- 2026-12-22T03:57Z canvas-control timing (asked by the coordinator): 29.8 s before the renderer update, 81.7 s after (remote machine, kit/t382-cursor-offset and main 6476e257), all 70 checks passing with the same details on both.
  - About 3 s more on each of 16 requests that open an entry or change the stage. Not the inspect idle (0 to 1 ms on both, no frames at rest).
  - Cause found: since the update, a headless window does not grow through the inspect resize (700x500 to 900x640 never reaches the layout; at once before), and stage.mjs resizeTo() waits 2 s for it, then goes on silently. After an open the fitted window is 528x400 instead of 528x288.
  - Sent to the coordinator with the code paths (fitWindow from every stage change and the agent canvas's start).
- 2026-12-22T04:05Z Product, more figures (remote machine, main):
  - Tasks app: first frame 88 to 97 ms median, its rows in the tree by 101 ms; 185 to 188 MB resident once idle. No earlier reference.
  - A window's open and close (window_frames.mjs): every row a third to a half cheaper than on 2026-12-18; the translucent fade at scale 2 still 68 ms a frame (11 a second) on the CPU painter.
  - threads.py as changed for T369: every row at or better than docs/threads.md; a press reaches the tree in 6.7 ms (26 in the reference).
  - Compositor (its check's own lines, run 50961888053): six windows at 800x600, 0.73 ms pixman, 5.97 ms GLES on llvmpipe; a whole 3840x2160 frame at 1.5, 10 ms pixman and 24 ms GLES the exact way, 185 and 83 ms the shrink way. Scale 2 is not measured by the check.
  - The shipped painter costs 30 MB PSS and 14 ms of CPU to first frame more than the CPU painter on a machine without a GPU (nothing sets RUNE_CPU_FIRST=only today).
- 2026-12-22T04:14Z Lists and threads benches (both changed for T369, not run since) ran on main:
  - lists.sh: no frame with an empty row in the waited-for React list or the template list, any script, either size; a far jump waits 12 to 13 ms median, 18 to 20 at worst (26 and 77 in docs/lists.md).
  - threads.py: every row at or better than docs/threads.md.
  - One reading unexplained: the glide script's worst interval is 380 to 390 ms in every mode, template list included.
  - Report written: kit/docs/perf-review/2026-12-22.md in my worktree (uncommitted).
- 2026-12-22T04:16Z Report committed on branch kit/t389-perf-review, head 647f649a (signed, [skip ci]), with its row in kit/docs/README.md. Ready for the coordinator to land.
- 2026-12-22T04:17Z checked: What was measured is written down, with the figures and how each was taken (a review that finds nothing says what it measured).
- 2026-12-22T04:17Z checked: A ranked list of cuts for the build system and for the product, each with its measurement, its cost and its expected gain.
- 2026-12-22T04:17Z checked: The cuts worth doing are tasks on the board, placed in the plan by the coordinator.
- 2026-12-22T04:17Z done

## Result

The desktop's first weekly performance review is on main (94d440a4): kit/docs/perf-review/2026-12-22.md.

What it measured: 80 workflow runs of one evening job by job, and the product on Linux on the build machine (start, memory, idle, typing, lists, threads, window animations, the Tasks app), with what it could not measure listed.

What came of it:
- a fault fixed the same night: main had skipped two arm64 suites since the plan job was added (e8bebc54);
- a regression of the renderer update found behind a silent wait (T410);
- power: an idle app wakes 38 times a second against a reference of 2.6 to 4 (T416, started);
- the build: x86_64 on branches only after arm64 (T417), the verdict from 18 to about 15 minutes (T418), waits that say so (T419);
- memory: 30 MB an app on machines without a GPU (T420), and where an app's 85 MB go (T421);
- one bench to settle (T422).

Not done by the review, left for the next: the compositor on a real GPU and at scale 2, a shell piece's own memory.

The next review is due in the week of 2026-12-28.
