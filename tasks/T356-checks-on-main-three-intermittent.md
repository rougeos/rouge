---
id: T356
title: Checks on main: three intermittent failures in two runs, one perhaps a real first-frame fault
status: in-progress
owner: checks agent
area: kit
created: 2026-12-21
updated: 2026-12-21T16:13Z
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
- 2026-12-21T15:29Z 1, first-frame.entries on Fade truncation (run 50822034599, arm64): read from the kept pictures (the job's logs artifact).
  - The bad frame is not the edge fade. The differing box is the Hebrew row ("כותרת ארוכה מדי…"): in frame 1 it is drawn as missing-glyph boxes, and from frame 2 in the Hebrew font. The fades are the same in both frames.
  - Cause, from the renderer's source at the pin (rune-text, fonts/system_fonts/dispatch.rs and runtime/font_families.rs): a live window loads a system fallback font it has not cached on a background thread, and draws at once without it, then lays out again when it arrives. Headless runs and snapshots load it synchronously, so the pictures never see it.
  - This entry is the only one in the components and prototypes with a script the preloaded fallbacks do not cover (Hebrew), so it is the first, and only, switch that needs an uncached fallback: the frame races the background load.
  - So it is a real fault against D70 (the first frame is the settled frame) for any text in a script whose font is not yet loaded, not a fault of the check. Sampling 120 fresh starts on the remote machine to say how often.
- 2026-12-21T15:34Z 2, canvas.switch: read 163 conformance logs of the last three days (every x86_64 run, every arm64 run on main).
  - The verdicts: arm64 2 FAIL, 3 UNJUDGED, 60 PASS; x86_64 4 FAIL, 16 UNJUDGED, 78 PASS. Every late switch is the Panning entry but four (LongLists twice, Curves, Commands). Panning's repeat visit (round 1) is the late one 16 times, its first visit 9 times.
  - Panning's first-visit render is two-valued: about 25 to 30 ms (3.5 to 4 frames) on the faster runners, about 38 to 50 ms (4.6 to 5.6 frames) on the slower ones. On arm64 the switch between them is at a speed ratio of about 1.0, not at 1.3.
  - So the failures are not slow runners missing the band: arm64 failed at ratio 1.07 (6.15 frames) and x86_64 at 1.25 (6.32) and 1.30 (6.07). On the slower class the worst switch is 4.8 to 6.5 frames whatever its ratio between 1.0 and 1.65.
  - Of the 98 runs with a ratio, a limit of 6 times max(1, ratio) fails none. The largest worst-over-ratio is 5.75 (arm64, 1.07, 6.15 frames), so the margin is thin. The cost: on a runner at 1.4, a Panning regression of up to about 60% would pass, where today the run is not judged at all.
  - Proposal sent to the coordinator; the check is unchanged until it answers.
- 2026-12-21T15:34Z canvas.switch, the agent's data (163 conformance logs of three days): arm64 2 FAIL and 3 UNJUDGED in 65 runs, x86_64 4 FAIL and 16 UNJUDGED in 98. 21 of the 25 late switches are the Panning entry, 16 of them its repeat visit. Its first-visit render is two-valued (25 to 30 ms on faster runners, 38 to 50 ms on slower), so the failures at speed ratios of 1.07 to 1.30 are the slow class's normal numbers, not the speed band's edge.
  - Ruling by the coordinator: the cause first (why a repeat visit to Panning costs more than the first, and why its render is two-valued), time-boxed; the rule (the limit scaled by the measured speed up to a ratio of 2) is held, because it would let a regression of up to 60% pass on a slow runner and reverses T252's line.
- 2026-12-21T15:41Z History of the three (163 conformance logs and 188 unit-pictures logs: every x86_64 run of three days, every arm64 run on main):
  - first-frame.entries on Fade truncation: once (arm64, 50822034599). Other first-frame failures of three days are other entries: the lock screen compare entry 7 times on 2026-12-19 (since fixed), the system change overlay once, and the port's taskbar entry 4 times (on kit/t042-rebase only).
  - canvas.switch: as logged above.
  - inline-text.mjs at scale 2 'did not end within 60 s': 7 times, not once (x86_64 6, arm64 1, every one on main), always that one script at scale 2, and each time after it had printed all nine of its checks. So it stalls after its work, at exit, not in a slow step.
  - Fade truncation sampled 120 fresh starts on the remote machine (18 cores, unloaded): 0 bad. Now 60 more with the canvas held to two cores beside three busy loops, as a loaded 4-core runner, and inline-text.mjs 300 times in a loop with its threads read if it stalls (remote 20261221-154129-d073).
- 2026-12-21T15:50Z 1, Fade truncation, reproduced on the remote machine (20261221-154129-d073):
  - Unloaded, 18 cores: 0 bad of 120 fresh starts.
  - With the canvas held to two cores beside three busy loops (a loaded runner): 3 bad of the first 34 starts, each frame 1 at about 100 ms, each the same box and the same 3,064 pixels as on CI.
  - The crops of bad against settled show the Hebrew row as missing-glyph boxes in the bad frame and in the Hebrew font when settled, in both columns; nothing else differs.
  - 3, inline-text.mjs, reproduced: 2 stalls in 300 runs of it alone on one set of scale-2 pictures. Every other run took 212 ms.
  - Each stalled run had printed all nine checks. Its process held three threads, the main thread, one V8 worker and the inspector's signal thread, all waiting on a futex.
  - So it is Node 26.15.0 locking up in its own teardown after process.exit, about once in 150 runs of this script. It is not a slow step. Measuring now which change avoids it.
- 2026-12-21T15:51Z Item 1, the agent's finding: not the fade. Frame 1 draws the entry's Hebrew row as missing-glyph boxes and frame 2 in the Hebrew font. In a live window the renderer loads a system fallback font it has not used yet on a background thread, draws at once without it and lays out again when it arrives; headless runs and snapshots load it at once, so pictures never show it. Reproduced on the remote machine: 0 bad starts of 120 unloaded, 3 of 34 with the canvas held to 2 busy cores, the same box and 3,064 pixels as on CI. The same code is at upstream's head.
  - Ruling by the coordinator: a fork option that makes a live window load a needed fallback before drawing (kit sets it), since D70 says the first frame is the final one; with its cost measured before it lands (the frame that first needs a new script, cold and warm, and in the middle of a scroll).
  - Item 3, the agent's finding: inline-text.mjs is not slow; Node locks up after process.exit in 2 of 300 runs of the script alone, every check already printed, three threads waiting.
- 2026-12-21T16:06Z 1, the fallback font fault: the fork patch is written, as the coordinator asked (a proposed file, for both tips), on kit/t356-flaky-checks.
  - The patch: App::fallback_fonts_before_drawing, a process-wide switch set at run start. Under it, a live window loads an uncached fallback on the laying-out thread instead of in the background, and does so at every path that starts the background load.
  - The same patch is written for today's pin and for patched-2026-12-21. The port copy is not compiled yet.
  - A behaviour part, fallback-fonts (shard 2), is written: fresh starts of a small test app held to two loaded cores, showing Hebrew and then Arabic lines, sampled as first-frame samples. It is UNJUDGED without a Hebrew and an Arabic font.
  - First cost numbers, 2 starts per configuration: the frame that lays out the new script takes 1 to 2 ms more with the option (a 3.0 ms frame becomes 3.4 ms; on 2 busy cores, 10 ms becomes 10.6 ms).
  - With the option the switch draws 2 frames instead of 3: the frame of boxes and the later relayout are gone.
  - Font files really do leave the page cache between starts: reading them takes 36.7 ms after eviction against 3.2 ms warm.
  - Now on the remote machine: the check's own rate (60 starts without the option, 60 with it), then 30 starts for each cost configuration (remote 20261261-160608-211d).
- 2026-12-21T16:13Z 1, the check's own rate, measured on the remote machine (20261221-160608-211d; an earlier entry misprints this id):
  - Without the renderer's option: 51 of 60 fresh starts showed a frame of boxes (85%), for Hebrew and Arabic alike, each at the second frame, about 15 ms after the press.
  - With the option: 0 of 60.
  - So the part runs 12 starts, about 40 s. Without the fix, all 12 pass with a probability of about 0.15^12, at the rate measured here.
  - The canvas alone (Fade truncation, 3 of 60 starts) was a weaker trigger than this small test app on two loaded cores.
