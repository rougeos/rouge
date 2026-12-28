---
id: T2322
title: Now playing — Check the timing of the audio meter’s fall to silence
status: done
owner: unassigned
area: kit
created: 2026-12-28
updated: 2026-12-28T08:16Z
parent: T1614
---

## Goal

The x86_64 system test levels.falls-over-0.4-s failed in main run 52241466661 on f20008fe4 (job 161564850684). The meter reached zero in 0.24 seconds. The test expects 0.30 to 0.70 seconds.

The same ten values appeared on arm64 in 0.41 seconds. The previous run 52239163671 measured 0.41 seconds on x86_64 and 0.45 seconds on arm64. No Kit or workflow files changed between those runs.

Compare sample time in kit/system/helper/src/levels.rs with wall time in kit/system/tests/levels.py and the pacing of tests/standin/pw-record. Check whether scheduling can change the observed interval before changing the meter or the test.

## Done when

- [x] Distinguish the elapsed time measured by the test from the duration of the audio samples. Identify why the ten readings reached zero early.
- [x] Check the result on x86_64 and arm64 and show that the test still catches a genuinely fast fall.

## Log

- 2026-12-28T08:16Z Tried in a hosted job (gh-52254267291, arm64) on main's 4646f0429.
  - As it is: ten steps, at nothing after 0.41 s, twice, both green.
  - With a fall twice as fast: five steps of about 0.21, red. With a fall too slow: never at nothing in the second that is read, red.
- 2026-12-28T08:16Z checked: Distinguish the elapsed time measured by the test from the duration of the audio samples. Identify why the ten readings reached zero early.
- 2026-12-28T08:16Z checked: Check the result on x86_64 and arm64 and show that the test still catches a genuinely fast fall.
- 2026-12-28T08:16Z done

## Result

Repaired on main with 4646f0429.
The meter was right: the ten values were the same in the red run. The stand-in for the recording tool had stood still for a moment on a loaded machine and then sent what it owed in one go, so the clock read 0.24 s for 0.4 s of sound.
The check now looks at the steps, each at most 0.11, and at the clock only for too long. It passes on arm64 and x86_64 (run 52249504200), and is red for a fall that is really twice as fast.
