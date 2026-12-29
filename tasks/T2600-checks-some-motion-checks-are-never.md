---
id: T2600
title: Checks: some motion checks are never judged on hosted machines
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T15:06Z
---

## Goal

Some checks end as "not judged" in nearly every run, since the hosted machines are too slow for the way they measure. The run is green, and nobody has checked anything.

Counted on 2026-12-29 over the last five whole framework runs, eight readings of each check:

- `onblack.content-comes-with-its-blur`, `onblack.content-goes-with-its-blur` and `onblack.content-starts-40-ms-behind`: never judged.
- `onblack.empty-goes-with-its-blur`: judged once. `onblack.notices-come-with-the-column`: judged twice.
- `canvas.switch`: judged once, and that reading was red.

Wanted is a way of measuring that a slow machine cannot spoil, such as a clock that the check moves itself, frame by frame. A longer wait or a wider limit is not it.

## Done when

- [ ] Each of the named checks is judged in at least nine of ten hosted runs, on both processors, or is taken out with the reason written down
- [ ] A real fault put back in each (the blur late, the fade cut short, a slow switch) turns it red on a hosted machine
- [ ] The kit run's summary names a check that was not judged in the last five runs, so that this is seen the next time without counting by hand

## Log

- 2026-12-29T12:44Z Seen on main too: run 52520131188 (042d55e640), x86_64, canvas.switch red for one entry of 130 (HowAComponentIsWritten, 6.48 frames, round 1). The job is run again by Apps; a second time for the same entry would be a finding.
- 2026-12-29T12:50Z The same run on main (52520131188), arm64: canvas.switch UNJUDGED again. The runner was 1.54 times slower than the measure expects; median 2.1 frames, worst 5.93, none late or missing. So the limit of 6 frames and the noise of a shared runner lie close together, on both processors.
- 2026-12-29T14:36Z One more of this kind: 'frame time, two hundred stuck windows' in the desktop's run, drawn without a graphics card (gles, arm64). p95 was 13.7 and 16.1 ms in two runs and 17.3 ms in a third on the same compositor code; the bound is 16.7 ms. The step ran alone with 3.6 processors free.
  - It needs what the canvas checks have: the runner's own speed is measured, and a slow runner gives no verdict instead of a red one.
- 2026-12-29T15:06Z Another run of main without a verdict (52542182632): the runners were 1.49 times (arm64) and 1.99 times (x86_64) slower than the measure, so canvas.switch judged nothing on either.
  - Figures: arm64 median 2.1, worst 5.9, none late; x86_64 median 2.4, worst 7.2, 11 late.
  - A verdict came in one of the last two runs of main, on one processor of two. That is the thing to repair: a measure that holds on a slow runner, such as counting the work done and not the time, or a second try on another runner.
