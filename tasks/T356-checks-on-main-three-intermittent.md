---
id: T356
title: Checks on main: three intermittent failures in two runs, one perhaps a real first-frame fault
status: done
owner: checks agent
area: kit
created: 2026-12-21
updated: 2026-12-21T23:21Z
---

## Goal

Three checks failed once each in main's two kit runs of 2026-12-21 afternoon (50822034599 on dd3531ac, 50823728912 on 385bfe94), none on the change that was landing. Each cost or will cost a re-run, and one may be a real fault.

1. first-frame.entries, arm64: the entry Foundations / Type / Fade truncation had one bad sample of five. Its first frame at 66 ms differed from the next in 3,064 pixels, in a box one line of text tall. It passed on x86_64 in the same run and on arm64 in the next. That entry is new (the edge fade's clamped text, T315): a last line drawn once without its fade and then with it would look exactly like this, and would be a fault of the product, not of the check.

2. canvas.switch, x86_64: the Panning entry took 6.07 frames against a limit of 6 on a runner measured exactly 1.3 times slower than the reference, where the check is not judged only above 1.3. The same check failed on arm64 earlier the same day at 6.33 frames and passed on a re-run.

3. unit-pictures, x86_64: 'did not end within 60 s: node packages/components/test/inline-text.mjs' at scale 2. Not seen before.

## Done when

- [x] For each: how often it has failed in the last three days of runs, on which architecture
- [x] The fade truncation entry: whether its first frame can be drawn without the fade (seen by sampling many starts), and if so the fix in the product with a check that fails without it
- [x] canvas.switch: a rule that does not fail by a hair on a slow runner (the limit scaled by the measured speed, or the not-judged band widened, with the numbers that justify it), and no real regression hidden by it
- [x] inline-text.mjs: why it can take 60 s (a hang or a slow step), with a fix or a reasoned limit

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
- 2026-12-21T17:04Z the cost of loading fallback fonts before drawing is measured. The worst frame passes 16 ms only on 2 busy cores, and it does so without the option too, so the choice is yours.
  - Setup: remote machine, the patched renderer, 30 fresh canvas starts per cell (remote 20261221-160608-211d). A frame's time is the frame probe's update plus its encoding. Each cell gives the median and the worst frame, in ms, without the option and then with it.
  - (a) the switch whose frame first needs a fallback in the process (Hebrew)
  - (b) a later switch, to another script (Arabic)
  - (c) a fling in a template list whose Arabic rows (from row 60) scroll into view mid-glide; the longest frame of the fling
  - Cold means the 72 Hebrew and Arabic font files were evicted from the page cache before each start. Reading them took 7 to 37 ms after eviction, against 3 ms warm.
  - Unloaded:
  - cold: a 3.1/4.4 → 3.4/5.3; b 4.2/5.8 → 5.9/9.0; c 6.0/8.1 → 6.9/8.9
  - warm: a 3.0/3.8 → 2.8/3.3; b 4.0/4.5 → 3.1/3.5; c 5.1/5.8 → 3.8/5.8
  - 2 busy cores (the canvas held to two cores, with a busy loop on each):
  - cold: a 6.8/9.9 → 7.4/15.3; b 8.0/10.2 → 12.1/17.1; c 11.7/17.3 → 8.3/14.1
  - warm: a 7.1/13.2 → 6.5/9.7; b 8.4/17.7 → 7.2/20.4; c 8.2/17.0 → 5.6/13.1
  - Frames over 16 ms: 3 of 300 with the option (all three in (b) on busy cores), against 4 of 300 without (one in (b), three in flings). Every frame of an unloaded machine stays under 9 ms either way.
  - What the option buys: each switch draws 2 frames instead of 3. The frame of boxes and the second layout are gone. When the font is warm, the option is even slightly faster, because that later relayout no longer happens.
  - What it costs: when the font is cold, the frame that loads it does the fontconfig match and the file map itself. That adds 1 to 3 ms unloaded, and about 4 ms at the median of (b) on busy cores.
  - My reading: what passes 16 ms is the busy cores, not the option. The option moves the busy-core worst from 17.7 to 20.4 ms, inside the noise of 30 samples, and with it no frame shows boxes.
  - The check is ready: the part fallback-fonts (shard 2), 12 starts. Its measured rate is 51 of 60 starts bad without the option and 0 of 60 with it.
  - Your choice: land it on these numbers, or take it to the owner.
- 2026-12-21T17:04Z Item 1, the cost of loading a fallback font before drawing, measured by the agent on the remote machine (30 fresh starts a cell; median/worst frame in ms, without the option then with it):
  - unloaded, cold fonts: first switch needing a fallback 3.1/4.4 then 3.4/5.3; a later script 4.2/5.8 then 5.9/9.0; a fling that scrolls a new script in 6.0/8.1 then 6.9/8.9
  - unloaded, warm: 3.0/3.8 then 2.8/3.3; 4.0/4.5 then 3.1/3.5; 5.1/5.8 then 3.8/5.8
  - two busy cores: frames over 16 ms are 3 of 300 with the option and 4 of 300 without
  - the option draws two frames a switch instead of three (no frame of boxes, no second layout); its cost is 1 to 3 ms on the frame that loads a cold font
  - the check: 51 of 60 starts bad without the option, 0 of 60 with it
  - Ruled by the coordinator: land it. Every frame of an unloaded machine stays under 9 ms either way, what passes 16 ms is the busy cores and not the option, and D70 wants the first frame final. Not a question for the owner.
- 2026-12-21T17:06Z The fork carries the option: patched at 922c13dc (tag pin-2026-12-21n), read by the coordinator before the push (8 files, 44 lines, off by default, a process-wide switch set at run start). Kit's pin moves on the agent's branch.
- 2026-12-21T17:17Z 3, inline-text.mjs, understood and fixed on the branch.
  - Measured on the remote machine, 1,000 runs of the script per variant, Node v26.15.0. Each run is bounded at 10 s, and an exit marker hooked on the 'exit' event shows where it stops.
  - As it is: 9 stalls in 1,000, every one after the exit event had run, so in Node's own teardown after process.exit. The stalled process holds its main thread, one V8 worker and the inspector's signal thread, all waiting on a futex.
  - With process.exitCode set and the process left to end by itself: 0 in 1,000.
  - With --v8-pool-size=1: 0 in 1,000.
  - With --no-concurrent-recompilation: it stalled on its first run (the count is still running).
  - The fix taken is the one that changes least: inline-text.mjs sets process.exitCode, with a comment naming Node 26.15.0, to be rechecked when Node moves.
  - On CI it struck 7 times in three days (x86_64 6, arm64 1), always this script at scale 2. 13 other test scripts end with process.exit and may carry the same risk; none was seen to stall.
- 2026-12-21T17:18Z Item 3, Node's lock-up, measured by the agent over 1,000 runs each of inline-text.mjs (Node 26.15.0): process.exit stalled 9 times, each after the exit event, inside Node's teardown; a natural exit through process.exitCode stalled 0 times, and so did a V8 pool of one thread. The script now sets exitCode, with a comment naming the Node version. 13 other test scripts end with process.exit and were not seen to stall.
  - Item 1: kit's pin is at 922c13dc on the branch, the backend sets the option, the part fallback-fonts is in; run 50854506612 with x86_64.
- 2026-12-21T22:32Z Resumed at 22:30Z after a stop by a usage limit (from about 17:47Z), at the owner's word.
  - Run 50854506612 (head 00af8942, with x86_64) read. fallback-fonts.first-frame passed on arm64 and x86_64 (12 starts, 0 with a frame between). Every job is green except the two known flakes: canvas.switch on arm64 (Panning, round 1, 6.72 frames, speed ratio 1.11, 3.98 free cores: not a slow runner) and inline-text's 60 s stall on x86_64. That x86_64 stall is the one the Node fix answers, which was not yet pushed.
  - The Node fix is pushed: head 42ffe0e3, with x86_64; its run follows.
  - The other test scripts that end with process.exit, run 300 times each on the remote machine, niced: 0 stalls each for window-corner, toolbar-size, shadows-elevation, shadows-window-macos, gradients, code-view and window-layout (each as CI runs it), and for gray and icons-at-1x-drawn (CI runs neither). checks.mjs already ends by itself (0 of 300; its comment records the same lock-up, found before). cap-centring did not run as CI runs it under my harness (exit 1, no session), so it is not measured. corners-vs-reference and shadows-vs-browser need resvg and a Chromium, and CI runs neither. So no other script is converted.
  - With --no-concurrent-recompilation, inline-text.mjs stalled on every run (36 of 36 before I stopped it).
  - Panning on the remote machine (18 cores, 6 runs of the switch bench): no revisit slowdown. Round 1 took 1.97 to 2.61 frames against 2.13 to 2.54 for round 0, and React's render is about half of each switch (16 to 22 ms). Now on 4 held cores with Node's GC traced (remote 20261221-223216-8ec4).
- 2026-12-21T22:35Z Main merged into kit/t356-flaky-checks after T359's three shards. fallback-fonts is last in shard 3; shards.py check passes (38 parts in 3 shards). Head 9c6a9910 with x86_64; its run replaces the one on 42ffe0e3. cap-centring is not measured in the process.exit pass: under my harness it did not run as CI runs it.
- 2026-12-21T22:54Z Panning's late revisit: what the traces show. No cause is proven yet, and nothing is changed.
  - The traces: the switch bench, as conformance runs it, 6 runs on all 18 cores and 4 runs held to 4 cores with Node's --trace-gc. Each switch's GC is read from the log between its trace and the one before.
  - Panning is the heaviest switch in the canvas: about 3,300 ops and 1,667 elements built, the two-pane Grid. React's render is half of the switch on any machine.
  - On 18 cores: 16 to 22 ms of render out of 33 to 44 ms in all.
  - On 4 held cores: 14 to 31 ms of render.
  - On CI arm64 (run 50854506612): 39 ms of render out of 81 to 92 ms in all.
  - No major GC (Mark-Compact) falls in any Panning switch.
  - A scavenge falls in most of them. First visits: 2.4 to 4.9 ms, with a 391 to 395 MB heap. Revisits: 6.3 and 7.1 ms in 2 of 4 runs, with a 415 to 422 MB heap; the other 2 revisits had none.
  - So a revisit can carry a young-generation pause two to three times longer, on a heap about 25 MB larger.
  - On a CI core at about 2.2 times the remote's time (92 against about 40 ms for the same switch), that is about 15 ms, roughly one frame of the two the revisit loses there.
  - The slow revisit does not reproduce on this machine: on 4 held cores round 1 takes 1.96 to 3.10 frames, against 2.74 to 3.00 for round 0. Its cores are too fast to show what a 4-core runner shows.
  - On CI the revisit's extra time appears even with all cores free: 6.72 and 6.88 frames in this run's two passes, with a speed ratio of 1.11.
  - My reading: Panning's budget is spent before anything goes wrong. Its first visit on CI is already 4.9 to 5.5 frames against a limit of 6, all React render of a large fixture. Then a revisit's scavenge and its jitter push it past 6. What would show the rest is the same GC trace on a CI runner: it would print Panning's two rounds with their pauses. That is a change to the conformance job, so I ask before making it.
  - The choices I see, in order:
  - (a) trace GC in the canvas.switch run on CI for a few runs, to confirm;
  - (b) treat Panning's size as the fixture's, not the framework's. Its Grid is a stress fixture, so it could be judged as a heavy entry with its own budget, as HEAVY's first visits already are, rather than against the 6-frame switch limit.
  - I would not widen the limit for everyone. Your call.
- 2026-12-21T22:54Z Item 2, the Panning entry's late revisit: the agent's traces (6 runs on 18 cores, 4 runs held to 4 cores with the collector traced). Panning is the heaviest switch in the canvas (about 3,300 ops, 1,667 elements); React's render is half of it on any machine (39 ms of 81 to 92 on a CI runner). No full collection falls in a switch; a young-generation pause does, two to three times longer on a revisit (6 to 7 ms against 2 to 5) on a heap 25 MB larger. On CI its first visit is already 4.9 to 5.5 frames of the 6 allowed, so a revisit's pause and jitter put it over. Not reproduced on the remote machine, whose cores are too fast.
  - Ruled by the coordinator: the entry is judged as a heavy entry with its own measured budget, as heavy first visits already are, for both its visits; the 6-frame limit stays for every other entry; no trace added to the CI job. The cost of building 1,667 elements (about 23 microseconds an element in React's render on a CI core) goes to the weekly performance review as a product figure.
- 2026-12-21T22:58Z Run 50915978380 on 9c6a9910 (main merged, with x86_64) is green on arm64 and x86_64, every job. Items 1 and 3 are offered for landing. Item 2, the coordinator's ruling: Panning is judged as a heavy entry against a budget of its own, set from the CI numbers. The 6-frame limit stays for every other entry, and there is no GC trace in CI. It comes as a second push after the landing.
- 2026-12-21T22:58Z Items 1 and 3 landed on main as 9c9e3d48 (branch 9c6a9910, run 50915978380 green on arm64 and x86_64, macOS compiled; the two lists merged by hand after T351's landing: 39 parts in 3 shards, fallback-fonts at the end of the third).
  - Main's renderer pin is now 922c13dc (the fork's tag pin-2026-12-21n). The main checkout's Mac module needs a rebuild for the owner's canvas to carry it; it is queued behind the port's Mac build (one build at a time).
  - Item 2 (the Panning entry's own budget) follows as a second small push.
- 2026-12-21T22:58Z checked: For each: how often it has failed in the last three days of runs, on which architecture
- 2026-12-21T22:59Z Item 2 is on kit/t356-panning-budget (from main 51f32920), head 69c09266.
  - Panning (entries/scrolling.canvas.tsx) is judged against 8 frames on both visits; every other entry keeps 6. The switch bench gains --budget ENTRY=FRAMES.
  - Both visits' frames print as own_budgets in the canvas.switch line.
  - The check's comment gives the CI figures: first visit 4.9 to 5.5 frames, revisit 6.7 to 6.9, at speed ratio 1.11 with about 4 cores free.
  - docs/ci.md, Unjudged by speed, has one line on why.
  - Why 8: the worst judged CI revisits seen (6.72 and 6.88) pass with a frame to spare, and a two-frame regression fails.
  - For the record, run 50915978380's green Panning: arm64 3.77 to 4.57 frames at ratio 0.96; x86_64 4.61 to 5.46 at 1.58.
- 2026-12-21T23:21Z Item 2's run 50920180640 on 69c09266 is green on arm64. canvas.switch PASS: Panning 3.78 and 3.70 frames against its own budget of 8, ratio 0.93; the assistive pass 4.50 and 4.73. Offered for landing.
- 2026-12-21T23:21Z checked: For each: how often it has failed in the last three days of runs, on which architecture
- 2026-12-21T23:21Z checked: The fade truncation entry: whether its first frame can be drawn without the fade (seen by sampling many starts), and if so the fix in the product with a check that fails without it
- 2026-12-21T23:21Z checked: canvas.switch: a rule that does not fail by a hair on a slow runner (the limit scaled by the measured speed, or the not-judged band widened, with the numbers that justify it), and no real regression hidden by it
- 2026-12-21T23:21Z checked: inline-text.mjs: why it can take 60 s (a hang or a slow step), with a fix or a reasoned limit
- 2026-12-21T23:21Z done

## Result

All three items are on main.
Fallback fonts and the Node exit stall: 9c9e3d48. The Panning entry's own switch budget: 8d27c111 (branch 69c09266, run 50920180640 green on arm64): 8 frames on both visits, both printed in every log; every other entry keeps 6.
The figures behind each are in the log above: 51 of 60 starts with a frame of boxes before the font fix and none after; 9 stalls in 1,000 runs of process.exit inside Node's teardown and none without it; Panning's first visit at 4.9 to 5.5 frames on a CI runner and its revisit up to 6.9 with a longer young-generation pause.
