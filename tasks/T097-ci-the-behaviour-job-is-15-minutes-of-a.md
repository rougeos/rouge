---
id: T097
title: CI: the behaviour job is 15 minutes of a 20 minute run; split it
status: done
owner: CI agent
area: kit
created: 2026-12-17
updated: 2026-12-18T01:05Z
---

## Goal

Measured 2026-12-17: a green run of the framework's checks takes a median of 20 minutes, and the behaviour job alone is about 15 (the components suite 12m56s, the Tasks app 0m59s, the worker 0m43s, the rest setup), where kit/docs/ci.md still says about 7.

Every landing waits for one such run on the combined tree, so this job sets how fast work lands.

Split the components suite into parallel jobs (by group of checks, each with its own session) so that a run is bounded by the build plus the longest shard, and correct the doc.

## Done when

- [x] The behaviour checks run in parallel shards on both architectures; no check lost (the count of PASS lines is the same as before the split).
- [x] A green run's time before and after, measured on at least five runs.
- [x] kit/docs/ci.md and the pointer in AGENTS.md state the measured times.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:29Z assigned: CI agent
- 2026-12-17T22:29Z started
- 2026-12-17T22:33Z Measured where the components suite's time goes (behaviour job of 5 green runs, arm64, 2026-12-17; steady within a few seconds): behaviour.py 247-251 s, prototypes 92-96 s, settled 33 s, prototypes settled 40 s, lists 259-290 s, blur 24-28 s;
  - Tasks 57 s, worker 42 s; npm, fonts, bundles and session start under 10 s.
  - One fixed wait is 140 s of it: App.wait_sockets (tests/lib/kitapp.py) waits for the demo's probe socket, which only the demo app opens, so each of the 14 app starts of the components suite (and 2 of the worker's, and the conformance suite's non-demo starts) sits out the full 10 s timeout.
  - Next biggest: lists.py's 54 glide checks at about 4.3 s each (reset, flick, idle, a 1.2 s settle), test design, left alone.
- 2026-12-17T22:35Z Branch kit/t097 pushed (346df06, baee001, c9735b2): wait_sockets waits for the probe socket only from the demo; behaviour.sh has named parts (--only, --list; settled checks selectable);
  - kit.yml runs behaviour in 3 shards per architecture (tests/ci/behaviour-shards) plus a check job per architecture (tests/ci/shards.py: every part in exactly one shard, summed counts, FAIL lines).
  - 16 jobs per run (was 10). First run on the branch started.
- 2026-12-17T22:52Z First run on kit/t097 (50174410524, c9735b2) green on both architectures: 539 PASS in the 3 shards (components 192+115+131 = 438, Tasks 90, worker 11), the same as main's unsplit behaviour job (438+90+11, run 50167158605, same kit tree).
  - Shards arm64 3m49s, 5m12s, 4m11s (were one 14m20s job); check jobs 5 s and 8 s. Push to last arm64 result 14m49s (before: median about 20m30s).
  - Conformance (10m16s) is now the longest job.
  - Not caused by this change: canvas.sidebar-scroll takes about 83 s in every run before and after (once 8 s), most of it a wait of up to 60 s for the canvas's entry count.
- 2026-12-17T23:30Z Found while testing T099: kit/tests/tools/ci status showed no FAIL lines for any failed job whose log has colour codes (gh api refuses such a log without --allow-escape-sequences, and the tool read the empty output as none).
  - Fixed on kit/t097 (not yet pushed: run 4 is in progress); checked on the T099 probe run 50182099566, where it now lists the compiler's errors.
- 2026-12-17T23:47Z Runs 2 to 4 on kit/t097 green (50177494789, 50180898874, 50183613940; 539 PASS each in the shards).
  - Push to last arm64 result: 14m49s, 14m55s, 14m23s, 14m47s (and 14m08s, 13m58s on kit/t099, same jobs); shards 3m46s to 6m04s; conformance 9m15s to 10m16s is now the longest job.
  - Seen once at a busy moment (about 23:00): test jobs waited up to 4 minutes for a runner after their build (runs 50177494789 x86_64, 50177750310 both architectures), the organization's 60-job limit shared by every run in flight;
  - with 16 jobs a run, three or four runs at once fill it. Run 5 (push of the ci tool fix) started.
- 2026-12-18T00:02Z Run 5 (50186203497, 13801d2, with the ci tool fix) green: push to last arm64 result 14m02s. After, five runs on kit/t097: 14m49s, 14m55s, 14m23s, 14m47s, 14m02s (median 14m47s).
  - Before, eleven green runs on main and kit/* today: 19m12s to 28m04s (median 20m48s; two on main waited 4 and 9 minutes for the previous main run, the concurrency group never cancels there). kit/docs/ci.md updated (541df9b);
  - final run on it started.
- 2026-12-18T00:02Z checked: The behaviour checks run in parallel shards on both architectures; no check lost (the count of PASS lines is the same as before the split).
- 2026-12-18T00:02Z checked: A green run's time before and after, measured on at least five runs.
- 2026-12-18T00:19Z Final run on kit/t097 (50188605506, 541df9b) green: 14m09s push to last arm64 result.
  - Reported to the coordinator; the AGENTS.md pointer sentence is proposed in the report (only the coordinator edits that file). Not marked done.
- 2026-12-18T00:22Z Agent reports the split finished on kit/t097 (541df9b): three behaviour shards per architecture with a guard that every part ran once;
  - push to last arm64 result 14m47s median over five runs against 20m48s; 539 PASS as before; a 10 s socket wait that every app start sat out is gone.
  - Not yet read or landed by the coordinator; the workflow change is told to the OS coordinator first.
- 2026-12-18T00:23Z Coordinator: kit/t099 (which holds T097) is 49 commits behind main and does not replay cleanly: main's behaviour.sh gained a caret part (T048) that no shard would run, and ci.md moved.
  - Sent back to the agent to merge main, put caret in a shard and get a green run on the combined tree before landing.
- 2026-12-18T00:24Z Merging origin/main into kit/t099 (coordinator's request). behaviour.sh conflict resolved: main's caret check (caret.tsx built, caret_height.py) is now a named part 'caret' between lists and blur.
  - Before adding it to the shard table, the guard on the real table fails as it should: 'FAIL shards.part-in-no-shard: caret (tests/ci/behaviour-shards)', exit 1.
- 2026-12-18T00:24Z Merged origin/main into kit/t099 (a merge commit, pushed).
  - Shards re-evened from main's run 50185720021 (one job: behaviour.py 250 s, prototypes 101 s, settled 33 s, prototypes settled 41 s, lists 308 s, caret 24 s, blur 28 s): shard 1 main,menus24,desktop,caret,blur;
  - shard 2 lists alone;
  - shard 3 unchanged. Checked my files against main's Compare removal and new pictures/bench: nothing of mine names the HEAVY lists, the pictures or fixed counts (only ci.md's counts, to be updated from the run).
  - Run on the merged tree started.
- 2026-12-18T00:48Z Run 50192056839 on the merged tree (f983ed9) green on both architectures.
  - Counts equal main's run 50185720021 per suite: components behaviour 468 PASS (shards 225 + 111 + 132), Tasks 90, worker 11 (569 behaviour PASS, 0 KNOWN, 0 FAIL); conformance 188 PASS 1 KNOWN;
  - snapshots 214, restart 8, switches 8; on both architectures.
  - Shard suites arm64 3m28s, 5m06s, 3m42s; jobs 4m11s, 5m50s, 5m29s.
  - Push to last arm64 result 13m23s (conformance 8m39s ends last). x86_64 build was cold (12m26s), so the run ended at 21m05s. ci.md updated (counts, caret, shard times), pushed; its run started.
- 2026-12-18T01:04Z Run 50195615396 on kit/t099 at 251e3b5 (the doc commit on the merged tree) green on both architectures: push to last arm64 result 14m43s; shards 4m12s, 5m44s, 4m34s; conformance 9m30s ends last.
  - Reported to the coordinator; nothing marked done.
- 2026-12-18T01:05Z checked: kit/docs/ci.md and the pointer in AGENTS.md state the measured times.
- 2026-12-18T01:05Z checked: Checked by the coordinator and on main.
- 2026-12-18T01:05Z done

## Result

The behaviour job is three shards per architecture with a guard that every part ran once; a green run takes about 15 minutes from push to the last arm64 result (median 14m47s over five runs, against 20m48s).

The coordinator read run 50195615396 on the branch merged with main:
- 569 PASS, 0 FAIL in the shards on both architectures, the same counts as main's unsplit run;
- landed on main as 76969ea with the tree identical to the tested one.

Left as the next limits: the conformance job (9 to 10 minutes, about 83 s of it one wait), runs on main queueing behind each other, and 16 jobs a run against the organization's 60.
