---
id: T356
title: Checks on main: three intermittent failures in two runs, one perhaps a real first-frame fault
status: in-progress
owner: checks agent
area: kit
created: 2026-12-21
updated: 2026-12-21T15:25Z
---

## Goal

Three checks failed once each in main's two kit runs of 2026-12-21 afternoon (50822034599 on dd3531ac, 50823728912 on 385bfe94), none on the change that was landing. Each cost or will cost a re-run, and one may be a real fault.

1. first-frame.entries, arm64: the entry Foundations / Type / Fade truncation had one bad sample of five. Its first frame at 66 ms differed from the next in 3,064 pixels, in a box one line of text tall. It passed on x86_64 in the same run and on arm64 in the next. That entry is new (the edge fade's clamped text, T315): a last line drawn once without its fade and then with it would look exactly like this, and would be a fault of the product, not of the check.

2. canvas.switch, x86_64: the Panning entry took 6.07 frames against a limit of 6 on a runner measured exactly 1.3 times slower than the reference, where the check is not judged only above 1.3. The same check failed on arm64 earlier the same day at 6.33 frames and passed on a re-run.

3. unit-pictures, x86_64: 'did not end within 60 s: node packages/components/test/inline-text.mjs' at scale 2. Not seen before.

## Done when

- [ ] For each: how often it has failed in the last three days of runs, on which architecture
- [ ] The fade truncation entry: whether its first frame can be drawn without the fade (seen by sampling many starts), and if so the fix in the product with a check that fails without it
- [ ] canvas.switch: a rule that does not fail by a hair on a slow runner (the limit scaled by the measured speed, or the not-judged band widened, with the numbers that justify it), and no real regression hidden by it
- [ ] inline-text.mjs: why it can take 60 s (a hang or a slow step), with a fix or a reasoned limit

## Log

- 2026-12-21T15:25Z started
