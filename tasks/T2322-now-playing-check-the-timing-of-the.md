---
id: T2322
title: Now playing — Check the timing of the audio meter’s fall to silence
status: queued
owner: unassigned
area: kit
created: 2026-12-28
updated: 2026-12-28T07:33Z
parent: T1614
---

## Goal

The x86_64 system test levels.falls-over-0.4-s failed in main run 52241466661 on f20008fe4 (job 161564850684). The meter reached zero in 0.24 seconds. The test expects 0.30 to 0.70 seconds.

The same ten values appeared on arm64 in 0.41 seconds. The previous run 52239163671 measured 0.41 seconds on x86_64 and 0.45 seconds on arm64. No Kit or workflow files changed between those runs.

Compare sample time in kit/system/helper/src/levels.rs with wall time in kit/system/tests/levels.py and the pacing of tests/standin/pw-record. Check whether scheduling can change the observed interval before changing the meter or the test.

## Done when

- [ ] Distinguish the elapsed time measured by the test from the duration of the audio samples. Identify why the ten readings reached zero early.
- [ ] Check the result on x86_64 and arm64 and show that the test still catches a genuinely fast fall.
