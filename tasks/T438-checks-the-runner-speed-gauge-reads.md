---
id: T438
title: Checks: the runner speed gauge reads arm64 runners in two groups at the same real speed
status: done
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T12:32Z
---

## Goal

The conformance checks judged by speed scale nothing by the runner. They print UNJUDGED when the runner's speed ratio is over 1.3. The ratio is the fixed workload's time (tests/lib/speed.mjs, `runner.speed`) over each architecture's reference (tests/conformance/speed-reference.json).

On 2026-12-22 (T389, T418), the arm64 gauge read in two groups. Over the same jobs, Panning's render, the slowest real work of the canvas switch, did not:

- First group, gauge 12.28, 12.36 and 13.44 ms (runs 50947067333, 50971817578, 50951152774). Panning 38.4, 39.3 and 39.1 ms. Worst switch 6.0, 5.5 and 6.3 frames.
- Second group, gauge 17.97, 18.11, 18.55 and 19.89 ms (runs 50954380806, 50943624123, 50938803430, 50957309732). Panning 40.6, 39.4, 38.9 and 41.0 ms. Worst switch 5.2, 6.3, 5.9 and 6.5 frames.

So the gauge said about 1.5 times slower while the work it stands for was 1.03 times slower. The four jobs of the second group printed UNJUDGED for switches that, on a runner of the first group, would have been judged and passed.

x86_64 did not show it on the same day: four jobs, gauge 10.27 to 20.71 ms, with Panning following (31.2 to 51.7 ms).

What could be behind it, not yet looked into: the workload being too short and caught by a slow first run (JIT, a CPU frequency step), or two kinds of arm64 runner hardware where the workload's mix favors one.

What would lift it: a gauge that tracks the checks' real work. Measure several workloads against Panning's render over a week of jobs, keep the one whose ratio follows it, or take the gauge's best of several runs.

## Done when

- [ ] The gauge's ratio follows a real render's within 15% over at least ten arm64 and ten x86_64 conformance jobs, read from the runs.
- [x] speed-reference.json and kit/docs/ci.md (Unjudged by speed) say how the gauge is taken and why.

## Log

- 2026-12-22T05:44Z A correction to the goal: x86_64's four jobs of 2026-12-22 read gauge 10.27, 11.49, 13.68 and 20.71 ms, with Panning 31.2, 24.5, 32.3 and 51.7 ms. Panning's range is 24.5 to 51.7, not 31.2 to 51.7. The point stands: on x86_64 the two move together, and the slowest gauge comes with the slowest render.
- 2026-12-22T06:54Z started
- 2026-12-22T07:01Z Cause found, on the remote build machine (arm64), branch kit/t438-speed-gauge. The gauge's render had not reached its steady time when it was timed.
  - In one process, the render's runs take 14, 8, 7.5, 7, 6.3, 4.6, 3.3, 3.4 ms, then about 2.7. There is a slower run near the twelfth (9 to 10 ms) in every process. Ten processes, the same shape each time.
  - speed.mjs timed runs 3 to 9 (two warm-up runs, then seven), which lie on that slope. Their median is wherever the engine's compiler had got to. So a runner whose compile thread was a little later read about 1.5 times slower.
  - The JavaScript loop is at its steady time from its second run. That matches jsMs being steady on arm64 (3.17 to 3.25 in all seven jobs) while reactMs read in two groups.
  - Remote, the old gauge: reactMs 4.03 to 5.91 over twelve processes.
  - The change (9f0e59f5 [x86_64]): sixteen warm-up runs, then the median of fifteen, about 0.3 s more.
  - Remote, the new gauge: 2.45 to 3.12, median 2.6, over twelve processes. With three busy processes beside it: 2.84 to 3.13.
  - The references must be derived again for the new figure, by the documented method, from this branch's conformance jobs. The run on 9f0e59f5 is the first.
- 2026-12-22T07:35Z Run 50995637932 on 9f0e59f5 [x86_64]: green on both architectures.
  - The new gauge in CI: arm64 reactMs 5.73 (jsMs 3.38), Panning render 26.2 ms. x86_64 reactMs 6.83 (jsMs 2.86), Panning 28.7 ms.
  - By the documented method: arm64 5.73 x 27.09 / 26.2 = 5.92, x86_64 6.83 x 25.02 / 28.7 = 5.95.
  - 8dff6905 [x86_64] writes the references 5.9 and 6.0 and the account in kit/docs/ci.md, Unjudged by speed.
  - Its run is the first check of the new references: ratio against Panning's own ratio in each job.
  - Ten jobs of each architecture on main then settle item 1.
- 2026-12-22T07:51Z Second arm64 job (run 51001671971, 8dff6905): gauge 8.55 ms, ratio 1.45 against 5.9. Panning's render 42.96 ms, 1.59 times the morning's 27.09.
  - The gauge says 1.45 where the real render says 1.59, within 10%.
  - The first job: gauge 5.73 (0.97) against Panning 26.2 (0.97).
  - Gauge over Panning across the two jobs: 0.219 and 0.199. With the old gauge, the same arm64 runners gave 0.31 to 0.49 for Panning renders of 38 to 41 ms.
  - Two arm64 jobs so far; ten are needed.
- 2026-12-22T07:55Z checked: speed-reference.json and kit/docs/ci.md (Unjudged by speed) say how the gauge is taken and why.
- 2026-12-22T08:10Z Run 51001671971 on 8dff6905 [x86_64]: green on both architectures, with no FAIL and no UNJUDGED in either conformance job.
  - Four jobs so far, gauge ratio against Panning's ratio to its morning render:
  - arm64, run 50995637932: 0.97 against 0.97.
  - arm64, run 51001671971: 1.45 against 1.59, 9% under.
  - x86_64, run 50995637932: 1.14 against 1.15.
  - x86_64, run 51001671971: 1.08 against 1.24, 13% under.
  - All within 15%. When it errs, it reads the runner a little faster than the render does, so a check on a slow runner is judged where it might have been UNJUDGED.
  - Item 1 wants ten of each, from main's runs once this lands.
- 2026-12-22T08:11Z Merged main (the workspace move a23c79a5 and the feed af6b2bfe) at 8d7250d0 [x86_64], pushed at 08:11. Its run checks the references on a tree with both.
- 2026-12-22T08:29Z Merged run 51007787226 on 8d7250d0, the tree with the workspace move and the feed. arm64 is green, with no FAIL and no UNJUDGED in conformance.
  - Gauge 9.72 ms, ratio 1.65 against 5.9. Panning's render 45.79 ms, 1.69 times the morning's: within 3%. The reference holds.
  - x86_64 is in progress, after arm64.
- 2026-12-22T08:49Z Merged run 51007787226, x86_64: green, with no FAIL and no UNJUDGED in conformance. The gauge read 9.58 ms (jsMs 5.08, a slow runner), ratio 1.60 against 6.0. Panning's render was 47.28 ms, 1.89 times the morning's.
  - So on this runner the gauge reads 15.3% under the real render's ratio, just outside the 15% asked.
  - Six jobs so far, gauge ratio against Panning's:
  - arm64: 0.97 / 0.97, 1.45 / 1.59, 1.65 / 1.69.
  - x86_64: 1.14 / 1.15, 1.08 / 1.24, 1.60 / 1.89.
  - On x86_64 the new gauge reads slow runners as faster than they are, more so the slower the runner.
  - A guess, not measured: the gauge times the render at its steady speed, after the engine has compiled it. Panning's first visit includes compile work, which a slow runner slows more.
  - The old gauge followed x86_64's slowest runner well (2.03 against 2.07 on 50951152774). It was arm64's bimodal reading that it got wrong.
  - On a slow x86_64 runner, a check is then judged where it might have been UNJUDGED. x86_64 decides no branch run.
- 2026-12-22T08:49Z The merged run (51007787226 on 8d7250d0, both architectures green as reported): on arm64 the new gauge follows the real render within 3% in all three jobs, so its two groups are gone. On x86_64 it reads a slow runner as faster than it is (ratio 1.60 against 1.89 on the slowest of three jobs), just outside the 15%.
  - The coordinator's call: the gauge prints both its cold and its steady figure with the real render's ratio in every job; arm64 is judged by the steady one; x86_64 by the larger of the two, which errs toward standing aside. The task's first item is then read from main's own runs, not from more branch runs.
- 2026-12-22T08:54Z The coordinator's choice: (c) in its cheapest form.
  - a09494a3 [x86_64], pushed at 08:50:
  - The gauge takes the render cold (runs 3 to 9, as before) and steady (after sixteen), in one series.
  - runner.speed prints both ratios. canvas.switch prints them beside Panning's ratio to its morning render (panning_ratio), so every job on main is a data point.
  - arm64 is judged by the steady ratio, x86_64 by the larger.
  - speed-reference.json holds both references and Panning's morning render.
  - ci.md has the six jobs' table, the rule, and that UNJUDGED prints only for a result that would otherwise have failed.
  - Checked on the remote: runner_speed() gives both ratios and judged_by, and too_slow() names the figure.
- 2026-12-22T09:29Z Landing run 51015072345 (a09494a3) green on both architectures.
  - conformance (arm64): steady 5.6 ms, ratio 0.95; cold 11.22 ms, 0.94; judged by steady, 0.95. Panning's ratio to its morning render: 1.03 (assistive round) and 1.03 (switch).
  - conformance (x86_64): steady 6.52 ms, 1.09; cold 13.65 ms, 1.33; judged by the larger, 1.33. Panning: 1.41 (assistive round) and 1.23 (switch).
  - Read: on x86_64 the cold ratio is the nearer to Panning's (1.33 against 1.23 to 1.41), the steady one under it (1.09). On arm64 both are within 0.1 of Panning.
- 2026-12-22T09:30Z The run with both figures (51015072345 on a09494a3, green on both architectures, as reported by the agent): arm64 steady ratio 0.95 against the real render's 1.03; x86_64 steady 1.09 and cold 1.33 against the real render's 1.41 and 1.23, so there the cold figure is the one that follows a slow runner, and the rule (the larger of the two) picked it.
  - Not landed on that run: main's framework tree moved three times since the branch's base (T433, T432, T440). The branch is merged into T436's, and one run lands both.
- 2026-12-22T09:31Z Merged into kit/t436-parts as dce716d3; run 51022860708 is T438's landing run, with T436 (main's T432, T433, T440 included).
- 2026-12-22T10:11Z Landing run 51022860708 (with T436) green.
  - arm64: steady 5.21 ms, 0.88; cold 8.03, 0.67; judged steady 0.88. Panning 1.05 (assistive) and 1.04 (switch).
  - x86_64: steady 6.95, 1.16; cold 14.97, 1.45; judged larger 1.45. Panning 1.41 and 1.24.
  - Against Done when item 1 (within 15% of Panning): x86_64's judged ratio is within it (1.45 against 1.24 to 1.41); arm64's steady 0.88 is 16% under Panning's 1.05 in this job, just outside. The arm64 cold figure (0.67) is still the one that wanders. Two jobs so far; item 1 stays open for main's runs.
- 2026-12-22T10:13Z Landing run is now 51031106516 (e82ee46e, with T436 and main's T371).
- 2026-12-22T10:46Z Landed on main as 50ee45c4 with T436. In the landing run the gauge read 1.57 on arm64 against the real render's 1.65, and on x86_64 1.46 (the larger of its two) against 1.84: there it reads a fifth under, and the page-switch check printed UNJUDGED on that slow runner instead of failing. The first item stays open: main's next five runs decide whether x86_64's reading is close enough.
- 2026-12-22T11:45Z Item 1, main's first three runs with the gauge (judged ratio against Panning's two ratios):
  - 51037540514 (50ee45c4): arm64 steady 1.54 vs 1.49 and 1.52; x86_64 larger 1.56 (steady 1.30, cold 1.56) vs 1.48 and 1.50.
  - 51038032147 (b24f9999): arm64 1.54 vs 1.51 and 1.61; x86_64 1.66 (steady 1.28) vs 2.04 and 2.41, canvas.switch UNJUDGED.
  - 51043655057 (08bfee93): arm64 1.45 vs 1.43 and 1.45; x86_64 1.79 (steady 1.49) vs 1.56 and 1.58, canvas.switch UNJUDGED. The run failed on behaviour-3, not on the gauge.
  - arm64: within 5% of Panning in all three. x86_64: +5%, -19 to -31%, +14%; its steady figure alone reads 12 to 47% under Panning, so judging by the larger is what keeps it near.
  - No healthy run failed: both UNJUDGED were on runners Panning also reads slow (1.56 to 2.41), and arm64 passed canvas.switch in the same runs, so no slowdown of the code was masked. Two more runs to read.
- 2026-12-22T12:32Z Item 1, main's runs four and five, and the five together.
  - 51044191812 (3842c447): arm64 steady 1.54 vs Panning 1.86 (assistive) and 1.59 (switch); x86_64 larger 1.53 (steady 1.33) vs 1.50 and 1.51.
  - 51051205044 (bd766ff2): arm64 0.93 vs 0.93 and 1.03; x86_64 1.18 (steady 0.94) vs 1.02 and 1.16.
  - Over the five, against canvas.switch's own Panning: arm64 +1%, -4%, 0%, -3%, -10%; x86_64 +4%, -31%, +13%, +1%, +2%. x86_64 read 20% or more under Panning only once, on the slowest runner of the day (Panning 2.04 and 2.41), where it still read 1.66 and marked canvas.switch UNJUDGED.
  - No healthy run failed on the gauge, and no slowdown got through: in each UNJUDGED job arm64 passed the same check in the same run.
  - The one outlier on arm64 is the assistive round's Panning 1.86 in run four, against 1.59 in the switch round of the same job.
- 2026-12-22T12:32Z done

## Result

The runner's speed gauge reads its fixed render cold and steady, on main since 50ee45c4.

Read by the agent in five runs on main, against the page-switch check's own slow render: arm64 within 10% in all five (+1, -4, 0, -3, -10%); x86_64 within 13% in four and 31% under in one, on the day's slowest runner, where the check was still set aside as unjudged and not failed.

No healthy run failed on the gauge and no slowdown got through: in both runs where x86_64 was unjudged, arm64 passed the same check.

The first item is left unticked on purpose: it asked for 15% over ten jobs on each architecture, and what was read is five runs with one x86_64 reading outside it. The coordinator closes on the purpose being met; if x86_64 starts failing healthy runs or hiding slow ones, that is a new task with the run's numbers.
