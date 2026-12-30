---
id: T2140
title: The framework's checks give their verdict in two thirds of the time
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-30T07:19Z
parent: T1394
---

## Goal

Since the desktop's checks take 13 and a half minutes (T2128), the framework's workflow `kit` decides how long a version waits: 26 to 32 minutes.

Read for the performance review (T1394): its build takes 590 to 610 seconds, its slowest behaviour part 1,320, and macOS 1,564.

First a table and no change, as for the desktop. What helped there: building once for a processor type, more parts with their times measured anew, and jobs that nothing waits for beside the rest.

At most 60 jobs of the whole project run at once, so more parts are worth it only where they end the run sooner.

## Done when

- [x] A table of kit.yml's jobs, read from two whole runs: what each waits for, builds, sleeps and tests, and the slowest shard with 8 and with 10 parts
- [x] The coordinator has chosen from it what is changed
- [ ] From the start of a whole run to its verdict, both processor types and macOS included: 18 minutes or less, read from three runs, with every check that was there before

## Log

- 2026-12-27T17:45Z started
- 2026-12-27T18:06Z The table for kit.yml, from two whole runs on main's code (52132717139, 52139055034; both with a cold renderer build) and one warm one (52137629578). Seconds, arm64 / x86_64.
  - Jobs: what each waits for, builds, takes.
  - plan: nothing; branch only; 10.
  - compositor: plan; compositor, touchpad tools, portal; 215 / 210-290. No one waits (ends before build).
  - debug check: plan; cargo check and clippy; 230. No one waits.
  - build: plan; system helper (3m04 to 6m52) beside the native module, vinput, scroll_trace (5m22 to 11m46), backend tests 20; cold 400-590 / 820-840, warm 290 / 290.
  - unit: build; cargo test 112, npm test 239, system helper's checks 249, task tool 99, three mount steps 165; 970-985 / 885-990.
  - conformance: build; one stage; 700 / 690.
  - pictures: build; snapshots 460; 545-550 / 600.
  - behaviour 1..6: build and compositor; 45-55 of app builds, then parts; 1: 1060, 2: 1010, 3: 990, 4: 975, 5: 1290, 6: 1170 / much the same, 5 up to 1370.
  - behaviour (guard): the six; 10.
  - macOS: plan; module 190 warm, 460 cold; the flick's window 400-470; then about 20 checks one after another, 530; 840 warm, 1130-1510 cold.
  - macOS 27: macOS; checks only; 510-575. Does not count in the verdict.
  - Start to the last job: 27.7 min warm (52137629578), 36 min cold.
  - Sleeps (arm64, hosted, time.sleep summed over every Python process, helpers that run beside a check included: an upper bound of what a shorter wait could give; shell sleep and node timers not counted): behaviour 1: 660, 2: 397 (partial: that job had no compositor), 3: 558, 4: 623, 5: 806, 6: 555, conformance 311, pictures 35. unit: not measured (node and cargo).
  - The slowest behaviour shard by the parts' own times (the two runs agree within 15):
  - 6 today: 1300.
  - 6 cut again by measured times: 1065.
  - 8: 810.
  - 10: 660.
  - The biggest single part is 330 (main, menus and tables in one process), so 10 is still even.
  - What follows:
  - 1. Behaviour at 8 is not enough alone: unit (985) then ends the run. Unit in two jobs (node: typecheck, npm test, translations; the rest: cargo, system, task tool, mounts), about 450-550 each.
  - 2. macOS: the flick's window compiles 31 crates again, the renderer among them, though the step's comment says the backend is compiled once. One cargo call for both, or the same features, should save about 400. Not tried.
  - 3. With 1, 2 and 8 shards, warm: 290 + 810 = 18.5 min. With 10: 290 + 700 (conformance) = 16.5 min. A cold renderer adds 5 to 9 min (x86_64 build 840): 18 is not reached in such a run by any of this.
  - 4. Jobs: 34 in a whole run today; 38 with 8 shards and unit split (both types 42), 42 and 46 with 10. The limit of 60 then does not hold a whole run and two branch runs at once.
  - My proposal: 8 shards with the times measured anew, unit in two, the macOS build once. 10 only if 18.5 is too much.
- 2026-12-27T18:06Z checked: A table of kit.yml's jobs, read from two whole runs: what each waits for, builds, sleeps and tests, and the slowest shard with 8 and with 10 parts
- 2026-12-27T18:18Z Eight parts, the unit tests in two jobs, the macOS build once. Not ten parts: the organization runs 60 jobs at once, and the 2 minutes gained would be lost waiting.
- 2026-12-27T18:28Z Three commits on kit/t2140-shorter-framework (859a8dbc5, b3595c65e, b7af7396a), from kit/joint-43c, not yet run whole.
  - Cause of the second renderer compile: the flick's window (macOS) and the scrolling tool (Linux) were built naming the backend alone, with default features on rune-font, rune-svg and rune-text-raster for its tests.
  - Unit is two jobs (unit, unit-rust). Behaviour is eight shards, 765 to 768 s of parts each by the times of runs 52132717139 and 52139055034 (longest of six: 1218 s).
- 2026-12-27T18:29Z Hosted check gh-52151420981 (arm64 Linux): after the module's build (54 renderer crates), the scrolling tool and the backend's tests compile 0; 98 tests passed.
  - Whole run 52152576878 started (both types at once, macOS), head d90cd45d6.
- 2026-12-27T18:59Z Run 52152576878 (d90cd45d6) passed, every job, both types and macOS. Renderer built cold, so were the reference's: 52149312574, the same tree without these commits.
  - 28 min 13 s from start to end (reference 34 min 9 s); arm64 verdict at 21 min 46 s.
  - Behaviour jobs 828 to 892 s (reference up to 1421). unit 304 and unit-rust 661 s (reference unit 957).
  - macOS: the flick's window compiled kit-backend-rune alone, 0 renderer crates, 164 s.
  - Same checks: counts equal per family with the reference's but for two new tests of the split; three x86_64 lines that were UNJUDGED there passed here.
  - main (the forty-third) merged as 32f61f7cd, not run again.
- 2026-12-27T18:59Z checked: The coordinator has chosen from it what is changed
- 2026-12-27T18:59Z Read and accepted: all 6,979 check names of the forty-third's run are in the new one, and two more. Joined to the forty-fourth version; the times without a cold renderer are read from its runs.
- 2026-12-27T19:00Z The cold case, for the performance review (not worked on). A new renderer pin has no carried build, so the first run builds it from nothing in three places before anything else:
  - build (arm64) 401 to 608 s (warm about 290 s before commit 1), build (x86_64) 616 to 840 s (warm about 290 s), the macOS module 308 to 550 s (warm about 190 s). Runs 52152576878, 52149312574 and the table's cold runs.
  - A run finds a carried build of main or of its own branch only, so a pin moved on a branch is built cold there and may be built cold again on main.
- 2026-12-27T20:22Z On main with 263f8fea7. Main's first run with it is 52166184257 (both processor types, macOS). Its time and two more are read for item 3.
- 2026-12-27T20:49Z First warm run on main with the split, 52166184257 (the forty-fourth), green: arm64 verdict 20:00 from the start, x86_64 ended at 21:20, macos-27 (decides nothing) at 25:37. 18 minutes is not met. Parts 735 to 764 s a shard; build (arm64) 326 s.
  - Found: the backend's tests went from 16-29 s to 62-89 s in the build job since commit 1. 'cargo test -p kit-node-host -p kit-backend-rune --lib' also links an empty test program of node-host, against the whole renderer. Likely repair, not tried: leave out --lib.
- 2026-12-27T20:50Z For the version after the forty-fifth, on kit/t2140-ten-shards: ten shards done (f6e676988), 597 to 609 s of parts each by run 52166184257, a job adding 70 to 120 s of set-up; longest parts of one file: main, menus, tables 328 s, lists 254 s, caret 232 s, prototypes 222 s.
  - Hosted trials of the backend's tests with and without --lib on both types: gh-52169543560, gh-52169551045.
- 2026-12-27T20:57Z Hosted trials, arm64 (gh-52169543560) and x86_64 (gh-52169551045): without --lib the tests take 22 and 23 s and compile the backend's test program and the macOS window's empty Linux program; the scrolling tool is not built again. With --lib, the node-host test program adds 74 and 83 s.
  - 101 tests pass both ways, from the same test binary. Repaired in e57d3523a.
  - The whole run waits for the forty-fifth on main.
- 2026-12-27T21:21Z The forty-fifth's run (52170767696, kit/joint-45, green, warm, first with ten shards): 19 min 23 s from start to end, both types and macOS. arm64 verdict at 18:08. 18 minutes is not met.
  - Behaviour is no longer the bound: its jobs take 664 to 723 s (arm64) and 638 to 736 s (x86_64). Now it is conformance (715 and 776 s) and unit-rust (799 s arm64; its step state-room 81 to 167 s since the last run), each after a build of 271 (arm64) and 374 s (x86_64).
  - The backend's tests are back to 23 and 29 s (were 89 and 101).
- 2026-12-27T21:21Z Ten behaviour shards, and a build without the empty test program, are on main with 95865a3af. The branch's whole run is 52170767696; the times for item 3 are read from main's own runs.
- 2026-12-27T21:23Z kit/t2140-conformance-two from the forty-fifth: conformance in two jobs (conformance-frames is 8 of the 25 groups, about half the time by 52170767696) and state-room.sh after the unit job. Whole run 52173577726 started, both types.
- 2026-12-27T21:42Z Run 52173577726 (kit/t2140-conformance-two, green, both types and macOS): 18 min 23 s from start to the last x86_64 job; arm64 verdict at 17:07. 18 minutes is missed by 23 s, in one run.
  - conformance 396 and 394 s, conformance-frames 344 and 391 s (were 715 and 776 in one job); unit 432 s with state-room, unit-rust 595 s.
  - Same checks as the forty-fifth's 52170767696: every count equal, but for runner.speed, reported by both halves now; one x86_64 canvas.switch that was UNJUDGED passed.
  - The bound now: the build (270 s arm64, 365 s x86_64) and then a behaviour shard (up to 725 s).
- 2026-12-27T23:55Z On main with f92f43261: conformance in two jobs, and the full disk's check beside the unit tests. Item 3's times are read from this run, the one before it and main's own.
- 2026-12-27T23:59Z Whole runs with conformance in two jobs, both processor types and macOS, from the start to the last job's end:
  - 18.4 minutes (52173577726), 26.3 (52181791295) and 23.4 (52187839185).
  - The two longer ones had a new pin of the renderer: with an empty cache the build took 7.7 and 9.4 minutes in place of about 5 and 6, and every test waits for it. In the longest one jobs also waited for runners.
  - So item 3 stays open: it is read from the next three runs whose pin has not moved.
- 2026-12-28T01:02Z The whole run 52196525433, with no new pin of the renderer: 20.0 minutes from the start to the last job's end, macOS included. The first of the three that item 3 asks for.
- 2026-12-28T01:32Z The forty-seventh on main (run 52199261201, both processor types and both macOS versions): the last test job ended 20 minutes after the run began, with 5 to 6 minutes of that waiting for a runner. The longest job is unit-rust: 11.4 minutes on arm64, 13.6 on x86_64.
- 2026-12-30T05:39Z Main's last five green runs took 25.7 to 32 minutes, against a goal of 18. Not met.
- 2026-12-30T07:19Z Nobody is at work on it: its agent ended two days ago, so it is the coordinator's again. It waits for the weekly performance review; the M1 laptop's list goes first.
- 2026-12-30T07:19Z assigned: kit-coordinator
