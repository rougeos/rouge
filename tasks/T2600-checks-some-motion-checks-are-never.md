---
id: T2600
title: Checks: some motion checks are never judged on hosted machines
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T12:50Z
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
