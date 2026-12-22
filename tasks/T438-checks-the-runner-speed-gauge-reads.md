---
id: T438
title: Checks: the runner speed gauge reads arm64 runners in two groups at the same real speed
status: in-progress
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T06:54Z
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
- [ ] speed-reference.json and kit/docs/ci.md (Unjudged by speed) say how the gauge is taken and why.

## Log

- 2026-12-22T05:44Z A correction to the goal: x86_64's four jobs of 2026-12-22 read gauge 10.27, 11.49, 13.68 and 20.71 ms, with Panning 31.2, 24.5, 32.3 and 51.7 ms. Panning's range is 24.5 to 51.7, not 31.2 to 51.7. The point stands: on x86_64 the two move together, and the slowest gauge comes with the slowest render.
- 2026-12-22T06:54Z started
