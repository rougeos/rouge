---
id: T418
title: CI: the framework's verdict to about 15 minutes
status: done
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T06:32Z
---

## Goal

The framework workflow's verdict goes from about 18 minutes to about 15.5.

From the weekly performance review (T389), four cuts that only move the verdict together, because the four test jobs are even:
- our crates are compiled twice in the build (the module, then the scroll trace tool): once, or in a job beside the build, saves 1.2 minutes of every run;
- the prototypes' pictures are 7.5 of the pictures job's 12.3 minutes and grow with every design round: take them at one scale;
- the clean-install check draws all 291 entries twice to prove that they load: load them, and draw one a file;
- move one part from the first behaviour shard to the third.

The tested module must stay the shipped one, and nothing that is checked today stops being checked: each cut says what fault would now be seen later, and where.

## Done when

- [x] The verdict's time on three runs after the change against three before, read from the runs; the tables in kit/docs/ci.md hold the new figures (they have drifted: pictures 12.3 minutes where the table says 4 to 6, conformance 12.8 where it says 9 to 10).
- [x] For each cut, what is no longer drawn or run and which other check still covers it.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:45Z started
- 2026-12-22T05:08Z Iteration 1, run 50975446325 on kit/t418-verdict 5e2bb1e9: green, every check passing.
  - From push to the last arm64 result: 16.8 min, of which 72 s was behaviour-3 and unit-pictures waiting for a runner.
  - Jobs: build 4m01s; conformance 10m56s; unit-pictures 9m13s; behaviour-1 10m43s; behaviour-2 12m16s; behaviour-3 11m16s.
  - Before (T416's run 50971817578, the same day): build 4m00s; conformance 12m50s; unit-pictures 9m15s; behaviour-1 12m04s; behaviour-2 10m10s; behaviour-3 10m34s.
  - Moving tasks to shard 2 overshot: shard 2's components took 10m21s this run (lists 338 s, windows 149 s, motion-set 119 s), plus tasks 1m29s.
  - Iteration 2: tasks back to shard 1, settled (about 33 s) from shard 1 to shard 2, switch stays in shard 3. Expected: shard 1 about 11.6, shard 2 about 11.3, shard 3 about 11.3 min.
- 2026-12-22T05:20Z The one-compile cut did not work as first written. In run 50975446325 the build job still compiled the backend twice, 1m25s for the module, then 1m18s for scroll_trace.
  - Measured on the remote: naming kit-node-host beside the example still compiles the backend a second time. The module's call has the backend with feature hunspell only, and a call that names the backend adds its default feature. That changes the crate's hash, so it is compiled again.
  - The fix: build-addon.sh takes cargo arguments after --, and CI builds the module and the example in that one call: -p kit-backend-rune --lib --example scroll_trace.
  - Remote: one call 58 to 61 s, against 37 + 37 s for two calls with the dependencies warm.
  - The module so built has the same code and features. Its backend's arguments differ by one cfg, feature=default, which is only hunspell and which no code reads. The file differs by its symbols' hashes, not byte for byte.
  - run.sh is back to main's form, since locally it helps nothing.
  - Iteration 3: 6bc4fde5 pushed at 05:20. It cancelled iteration 2's run (4714750b), my mistake: I pushed while that run was in progress. Iteration 3 carries iteration 2's shards too.
- 2026-12-22T05:40Z Iteration 3: run 50980006574 on 6bc4fde5, green on both architectures (x86_64 at once, since this branch predates T417). The push was at 05:20:13 and the arm64 verdict at 05:37:14: 17.0 min. Before T418: 17.3 (run 50971817578).
  - build 3m47s (4m00s). The module and the example in one cargo call took 2m36s against 1m25s + 1m18s. The second backend compile is a few seconds; the cost is the two thin-LTO links. It saved 7 s, so it was dropped in 4a4f23ff, and the build stage and build-addon.sh are main's again.
  - conformance 10m44s (12m50s). clean-install with one entry a file: 56 entries, 22.6 s, against 118 to 158 s for 291.
  - unit-pictures 9m20s (9m15s). The prototypes at scale 2 only: scale 1's 70 s and its checks are gone. But this runner drew everything about 1.2 times slower (scale-1 components 15.9 s against 13.2, prototypes scale 2 213 s against 186), so the job shows no gain. About 1.5 min at equal speed.
  - Shards 12m20s, 10m56s, 10m54s (12m04s, 10m10s, 10m34s). Shard 1 is now what ends the run.
  - Speed reference re-derived: arm64 12.0 ms, x86_64 10.3, from 11 conformance jobs. On arm64 the gauge reads in two groups (12 to 13 ms, or 18 to 20) while Panning's render stays at 38 to 41 ms. That needs a task of its own, written in ci.md.
  - Not reached: a verdict of about 15 minutes. The three shards hold about 33 minutes of work, so evened they are about 11 minutes each, plus the 3m47s build. 15 needs a fourth shard (one more runner a run on each architecture) or less work in the shards.
  - Docs: ci.md's job table has today's figures beside 2026-12-17's; 054c8012 is the last commit, [skip ci].
- 2026-12-22T05:40Z For each cut, what is no longer drawn or run and what still covers it:
  - The prototypes' pictures at scale 1 are no longer drawn. Still covered: the components they are built from are drawn and checked at both scales (checks.mjs, icons). The prototypes are drawn and checked at scale 2 (checks.mjs, window-layout, blur light and dark). The behaviour parts prototypes, prototypes-settled and prototype-windows drive them in a scale 1 session. What is lost: a fault in a prototype's own layout that only scale 1 shows, which a designer on a scale 1 display or the canvas sees.
  - clean-install draws the first entry of each file, 56 of 291. Still covered: every entry file is still loaded after the clean npm ci, and fileErrors and failed are still checked. That is what the check exists for: the lock file once did not link two packages and every entry failed to load. All 291 entries are drawn by the pictures job, from the ordinary install, at both scales. What is lost: an entry that draws in an ordinary install but not in a clean one, while its file's first entry draws.
  - Shards: nothing is dropped. shards.py check still holds that every part runs once.
  - One cargo call: dropped, nothing changed.
  - Item 1 is half met. Two runs after: 16.8 (50975446325) and 17.0 (50980006574). One full run before on the same day: 17.3 (50971817578), and the review's week median of 18.1. The third run after comes with the next push or with the landing.
- 2026-12-22T05:40Z checked: For each cut, what is no longer drawn or run and which other check still covers it.
- 2026-12-22T06:10Z Run 50984997230 on 7403605a, the merge of main with the new parts placed: green on arm64 (the branch asks for no x86_64). Push at 05:53:06, verdict at 06:08:41: 15.6 min.
  - build 3m20s, unit-pictures 9m18s, conformance 10m35s, shards 11m47s, 11m07s and 11m08s.
  - Item 1, push to the arm64 verdict, three runs each side:
  - Before: 17.3 (50971817578), 16.9 (50974713974), 17.8 (50982065061, dispatched). Median 17.3.
  - After: 16.8 (50975446325), 17.0 (50980006574), 15.6 (50984997230). Median 16.8.
  - The cuts take about half a minute to two minutes off the verdict, depending on the build and the runners. The shards bound it now, and the fourth shard (T436) is what takes the rest.
  - The tables in kit/docs/ci.md hold run 50980006574's figures. This run's are within a minute of those.
- 2026-12-22T06:10Z checked: The verdict's time on three runs after the change against three before, read from the runs; the tables in kit/docs/ci.md hold the new figures (they have drifted: pictures 12.3 minutes where the table says 4 to 6, conformance 12.8 where it says 9 to 10).
- 2026-12-22T06:11Z checked: Checked by the coordinator and on main.
- 2026-12-22T06:11Z done
- 2026-12-22T06:32Z x86_64 on main, read from main's run 50988065924 on 11c36408, the first with T418 (its run on e33409c8 was cancelled while pending): green.
  - Shards 12m13s, 12m06s and 10m47s.
  - conformance 10m24s. clean-install PASS: 56 entries, 20.0 s, no fileErrors.
  - runner.speed 13.93 ms against the new reference 10.3, ratio 1.35. No UNJUDGED and no FAIL line.
  - The shard guard runs on arm64 only (behaviour (arm64), PASS). The x86_64 shards ran the same table and each passed.
- 2026-12-22T06:32Z x86_64, which the landing's branch run had not shown, is read on main's run 50988065924: green; the three shards 12m13s, 12m06s and 10m47s; the clean-install check passes (56 entries in 20 s); the speed gauge judged, no line unjudged.

## Result

On main as e33409c8, from head 7403605a on run 50984997230, read green on arm64.

A push now gets its arm64 verdict in a median of 16.8 minutes, from 17.3 (three runs each side; the last one 15.6).

What is no longer drawn: the prototypes at scale 1 in the pictures job, and all but the first entry of each file in the clean-install check. The components, the Tasks app and the examples are still drawn at both scales.

Not shown by that run: x86_64, which a branch run does not start for these files; main's run on the landing judges it.
