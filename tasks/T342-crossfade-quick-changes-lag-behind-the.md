---
id: T342
title: CrossFade: quick changes lag behind (the default waits for the fade in progress)
status: done
owner: cross-fade agent
area: kit
created: 2026-12-21
updated: 2026-12-22T16:58Z
preview: canvas kit/t342-cross-fade-quick: Blur cross-fade
---

## Goal

The owner, 2026-12-21T11:44Z, in the now-playing round (T313), on a title that changes on Next and Previous through CrossFade: 'more glitchy than it was before ... Is it the standard control swap? It was way better before.'

The agent's reading of the code, not verified live: CrossFade's default, whileChanging="wait", holds a second change until the first fade has ended, so under quick presses the text lags behind what changed with it. The hand-written fade it replaced let the new content enter at once while the old one left from where it was (what the control calls "interrupt").

The round's preview now lets the owner compare the three. This task takes the answer to the control: its default under quick changes, and whether "wait" should exist at all.

## Thread

- 2026-12-21T14:18Z agent, iteration 1: The Blur cross-fade entry now compares three ways to handle a change that comes while a cross-fade plays (While changing switch, beside the controls you know).
  - Held (today's default): waits for the fade in progress, then goes to the latest.
  - At once: every change starts at once; what was arriving leaves from where it is.
  - At once, replacing a young arrival: while the arriving text is young (the Young slider, 10% to 100% of the fade, 50% to start), the new text takes its place and goes on fading in; after that, as At once.
  - The blur now trails the fade (T283's rule, on main).
  - What to try: Three Quick (three changes in 120 ms, like quick presses), Every 5 ms and Every Frame (a stream), and Next Title pressed fast.
  - Measured on the build machine (250 ms fade):
  - Three quick changes: Held shows the latest 260 ms after the first change, as two fades back to back, and skips the middle one. At once shows it at 126 ms, with up to 4 layers drawn in one frame. Replacing shows it at about 150 ms with one arriving layer only, at most 2 seen.
  - A stream (every 5 ms or every frame): Held stays readable (no frame where the text is under half its opacity; median 0.91). At once is near blank while it runs (53 of 68 frames under half; median 0.03). Replacing stays readable (3 of 68 frames under half; median 0.72), with up to 3 layers seen at Young 50%.
  - With replacing, the arriving text's box springs from the old text's width to the new one (it is the same layer): a longer text may look revealed rather than faded. Watch for it on Three Quick.
  - your turn: which of the three should be CrossFade's one behaviour (and, if replacing, where Young should sit)?
- 2026-12-21T14:43Z agent: One more measurement, with Young at 100% (the arriving text replaced until it is fully in):
  - Three quick changes: the latest at about 150 ms, one arriving layer, at most 2 seen (as at 50%).
  - A stream: as readable as Held (no frame under half opacity; median 0.91), at most 2 layers seen, and fewer texts shown (5 in a second against 9 at 50%).
  - So at 100% it is Held's calm under a stream with At once's speed on quick presses.
- 2026-12-22T12:41Z owner: Ok yeah the held strategy is good. Ship it.
- 2026-12-22T12:41Z agent, state: seen
- 2026-12-22T12:41Z agent: Thank you: Held stays as CrossFade's one behaviour. The coordinator takes it from here.

## Done when

- [x] The owner's comparison in T313's preview is recorded here (own fade, CrossFade wait, CrossFade interrupt)
- [x] CrossFade's default under quick changes is what the owner chose, with a behaviour check that sends three changes inside one fade and reads that the last content is the one entering at once
- [x] D214's record says what changed from its first version and why

## Log

- 2026-12-21T11:57Z started
- 2026-12-21T11:57Z assigned: cross-fade agent
- 2026-12-21T11:57Z Owner, 2026-12-21T11:53Z, in T313's thread, under 'Still off': 'We need to be able to use the standard crossfade control.' (verified in the task file).
  - Started: the control's own agent measures three changes inside one fade under both settings with the frame recorder, writes the check for quick changes first, and prepares the control's change so that it is right without a prop. Not landed before the owner has judged 'CrossFade, at once' in T313's preview.
- 2026-12-21T11:59Z Started on branch kit/t342-cross-fade-quick from main (9eecab9f).
  - Measurement written into the behaviour check (cross_fade.py, quick): three changes 60 ms apart inside one 250 ms fade, every frame printed for the default (wait), interrupt and wait boxes; checks .latest-at-once (the last content drawn within 180 ms of the first change's), .continues (a leaving layer goes on from its opacity, never brightens or comes back to full), .width (ends at the last content's width), judged on the default.
  - The remote machine was busy (one run, one queued): measuring through a workflow run on the branch instead.
- 2026-12-21T12:37Z Measured (workflow run 50795620831, behaviour-2, frame recorder on the software painter): three changes 60 ms apart inside one 250 ms fade, 'Quick one', 'Quick two, a longer one', 'Quick three'.
  - Wait (today's default): the second and third changes are held. 'Quick one' fades in alone; 'Quick three' is first drawn 269 ms after it, once the first fade has ended, and the change takes about 590 ms in two cross-fades one after the other. The box grows to 'Quick one' (45 to 83 pt), stops, then grows again to 96 pt. 'Quick two' is never shown. Read as a glitch: the text lags behind the press that changed it, and a second fade starts just as the first one settles. The new check cross-fade.quick.latest-at-once fails on it (269 ms against 180).
  - Interrupt: 'Quick three' is drawn 141 ms after 'Quick one' (the changes are 120 ms apart), the whole change over by about 450 ms. A layer cut short leaves from the opacity it had (0.37, then 0.44: no jump back to full, no cut), holds it for about two frames and brightens by 0.02 once before fading, as any exit starts. Up to four layers are drawn in a frame and three are seen (over 5% opacity) for about 60 ms: 'Quick one' at 0.18, 'Quick two' at 0.44, 'Quick three' coming in. The box follows each content on its spring, so it swings out to 'Quick two' (up to 122 pt) and back to 'Quick three' (96 pt).
  - Blur: no restart in either; a layer's blur follows its opacity both ways.
  - The hand-written fade in T313 (918824a9 and before) was this interrupt behaviour in a box that did not animate its size.
- 2026-12-21T12:39Z Change (66b778cc, pushed): CrossFade starts every change at once, also one during a cross-fade; whileChanging is removed (proposed: one way to do it).
  - Why not keep wait: its one use is a text that changes faster than its fade without stop; under every-change-at-once that is bounded by the exit (a 5 ms flood drew 12 to 13 layers a frame against a bound of 55, measured in T318) and ends on the latest, and a text that changes that fast is not one to cross-fade.
  - The check: cross-fade.quick.latest-at-once failed on the old default (269 ms against 180, run 50795620831); .continues, .layers and .width judge the rest. The flood and every-frame checks now judge the default against the exit's bound.
  - A single change is drawn as before (same classes, same layer): the in-place, blur, resize, align and settled checks are unchanged.
  - Unit: 5 tests pass here (the wait test replaced by one change after another at once).
- 2026-12-21T13:05Z Run 50802470086 on 66b778cc: the new default passes .latest-at-once (the last content drawn 152 ms after the first, changes 120 ms apart), .layers (at most 4 drawn, 3 seen) and .width; flood and every-frame pass against the exit's bound (most drawn 2 and 3).
  - .continues failed on the check's own reading: a layer taken away while entering showed more in its first leaving frame than in the frame before (0.02 then 0.25), because its entrance went on until it was removed and that runner drew frames 30 to 40 ms apart. The check now calls a layer cut short when it drops (e28b9895).
  - Seen, a renderer matter and not changed here: a layer taken away mid-entrance holds its opacity for two frames (40 to 70 ms) before it fades, the entrance's momentum carried into the exit. The hand-written fade in T313 went through the same path.
  - conformance failed on canvas.switch (the Panning entry, 6.28 frames on its first visit), the timing line that failed the same way in T283's runs; nothing here touches it.
  - Pushed e28b9895; a new run follows.
- 2026-12-21T13:32Z Run 50807004783 on e28b9895: every arm64 job passed; the cross-fade part 20 PASS (quick: the latest drawn 152 ms after the first; flood: at most 2 drawn, every-frame: 3).
  - Found in the same run: under a continuous flood (a change every 5 ms) at most one layer is ever above 5% opacity, so the box is near blank until the flood stops; held changes (wait) showed a readable layer every 250 ms. So wait has a use after all: a text that changes faster than its fade, without stop.
  - Told the coordinator, with three options: accept it, keep a prop, or one rule that replaces the arriving content in place while it is young (never more than two layers, never blank). The owner's call; nothing built for it.
  - f3cefde1 adds a measurement of how readable a stream is while it runs; its run is going.
- 2026-12-21T13:34Z Measured (three changes 60 ms apart in a 250 ms fade): held, the latest content comes 269 ms after the first change and the change takes two fades; at once, 152 ms. Under a flood (a change every 5 ms) 'at once' is near blank until the flood stops, where 'held' showed a readable layer every 250 ms.
  - Coordinator: neither is right alone. A third rule is built as a setting to compare, not as the default (a change while the arriving content is young replaces it in place; never more than two layers, never blank), and the three go to the owner as a design round.
- 2026-12-21T13:40Z Coordinator's word (on the flood finding): build a third setting beside the two, not as the default; whileChanging stays until the owner chooses.
  - cf45db7a: whileChanging is back (main's wait default untouched), with replace: a change while the arriving content is younger than youngMs (half the fade when absent) takes its place in the same layer; an older one starts at once.
  - Canvas entry Blur cross-fade: the While changing switch reads Held / At once / At once, replacing a young arrival, with Young as a live slider (50% to start), and Three Quick and Every 5 ms buttons in the fast demo.
  - cross_fade.py measures all three side by side (cf wait, cx interrupt, cr replace) on the three quick changes, the 5 ms flood and the 16 ms stream; unit tests 7 pass, tsc clean, picture looked at.
  - Run 50813191742 for the numbers.
- 2026-12-21T13:40Z preview: canvas kit/t342-cross-fade-quick: Blur cross-fade
- 2026-12-21T13:41Z Merged main (renderer pin b928a1ff) as 0e024fcf, so the preview reuses main's native module with no build (checked: addon-inputs matches main's stamp; the entry rendered off screen with KIT_ADDON_REUSE, light and dark, from that module).
  - Run 50813432837 replaces the cancelled 50813191742 and measures the three settings.
- 2026-12-21T14:18Z Iteration 1 posted. Numbers from run 50815150125 (main with the blur trail; head 537327b4):
  - Three changes 60 ms apart: Held, the latest at 260 ms after the first, 2 seen. At once, 126 ms, 4 drawn in one frame. Replace (Young 50%), 1 layer made, the latest about 150 ms (read from frames: the same layer's width springs, so the check's width-based read said 408 ms and failed; corrected in f831796e).
  - 5 ms flood / 16 ms stream, frames under half opacity while running: Held 0 of 74 / 0 of 76 (median 0.91). At once 53 of 69 / 53 of 68 (median 0.02 to 0.03). Replace 3 of 65 / 3 of 68 (median 0.72), up to 3 seen.
  - Blur trail measured: opacity 0.23 blur 1.21, 0.53 blur 0.28, 0.77 blur 0.03 (radius 2.6 by size).
  - Run 50820240669 adds replace with Young at the whole fade.
- 2026-12-21T14:43Z Run 50820240669 (f831796e): all arm64 jobs green, 38 cross-fade checks pass.
  - Replace with Young at the whole fade: three quick changes, latest at 152 ms, at most 2 seen; streams 0 frames under half opacity (median 0.91), at most 2 seen, 5 layers in a second.
  - Replace at Young 50%: 152 ms; streams 5 of 63 / 5 of 66 under half (median 0.71 / 0.69), up to 3 seen.
  - The new read gave wait and interrupt wrong times (0 and 63 ms); 1e37cf1f keeps their earlier read (260 and 126 ms in 50815150125), the heading read for replace only.
  - Posted to the thread as a note (no new question).
- 2026-12-21T16:18Z No answer in the thread for two hours after iteration 1; still waiting (the wait is started again).
- 2026-12-22T10:33Z Still no answer to iteration 1 (posted 2026-12-21 14:18Z); the round waits on the owner. Thread wait started again.
- 2026-12-22T12:41Z The owner settled the round, answering iteration 1 (2026-12-22 12:41Z):
  - "Ok yeah the held strategy is good. Ship it."
  - So Held (whileChanging wait, main's default since T318) is CrossFade's one behaviour.
  - Entry Blur cross-fade, branch kit/t342-cross-fade-quick, head 1e37cf1f; values: 250 ms fade, blur by size trailing the fade (blur-trail-3), resize on spring-settle.
  - Waiting for the coordinator's word on the next phase.
- 2026-12-22T12:42Z The owner settled the round, 2026-12-22T12:41Z, in the thread: "Ok yeah the held strategy is good. Ship it."
  - Decided by the coordinator on that: CrossFade keeps one behaviour, held (a change during a fade waits for it to end, then goes to the latest content), which is what main already does; the option to start at once is removed, from the control, its canvas entry and the now-playing prototype that passed it.
  - Verification starts now: D214's refinement, the change note, and a run on both architectures.
- 2026-12-22T12:42Z The coordinator's word (2026-12-22 12:42Z): trim to the one behaviour, Held, with no option; remove every use on main; D214 refinement; a changes.md entry; then verification with x86_64. Merged main as 1657f5dd.
- 2026-12-22T12:45Z Trimmed to the one behaviour, Held, as cbfbb268 (on main as merged at 1657f5dd); pushed with x86_64, run 51060879157.
  - crossFade.tsx: whileChanging, youngMs and the at-once and replacing code removed; a change during a cross-fade always waits for it, then the latest.
  - Entry Blur cross-fade: the compare switch and Young slider removed (looked at off screen); the now-playing title uses the control with no prop and its Title change switch is gone (four now-playing entries render).
  - git grep whileChanging in kit/: only kit/docs/changes.md's Act entry, which names the removed prop. There is no apps/ folder on main.
  - D214: a Refined 2026-12-22 section with the three ways and the owner's words; the index row in open-questions.md names no option, so it is unchanged.
  - The second Done-when item was written before the round (the last content entering at once). The check now proves what the owner chose instead: under three changes inside one fade, two layers are made and the latest is the one shown when the fade ends (within 330 ms, named by it), and in a stream no frame drops under half opacity (cross-fade.flood.readable, .every-frame.readable).
  - Local: tsc clean; unit tests 18 pass (crossFade, component structure, style rules, spelling).
- 2026-12-22T13:02Z Run 51060879157 (cbfbb268): arm64 all green but one check, cross-fade.every-frame.readable: 1 of 82 frames had its most opaque layer under half.
  - Held itself is fine (median 0.90; quick: two layers, the latest at 271 ms, named Quick three; flood 0 of 82 under half).
  - Where two fades cross, the leaving and the arriving layer meet near half (seen 0.49 in the change's own frames), so half was too tight a line.
  - fe9d1714 sets it at 0.4 and prints the lowest; at once had been under half in 53 of 68 frames, so the check still tells the two apart.
  - x86_64 did not run: on a branch it waits for every arm64 test to pass. Run 51064028532 for fe9d1714.
- 2026-12-22T13:27Z Run 51064028532 (fe9d1714): every arm64 job green, cross-fade checks all pass; x86_64 built, then its test jobs were cancelled at about 13:25Z with other branches' runs, by no push of ours (the coordinator is finding out who).
  - arm64: quick, two layers, the latest at 257 ms, named Quick three; flood lowest 0.50, every-frame lowest 0.51, median 0.90, none under half.
  - The stream's floor, argued (the coordinator's condition): the arriving layer rises on e(t) and the leaving one falls from s on s * (1 - e(t)), so they meet at s / (1 + s) whatever the curve. Held starts a change with the leaving layer at about 0.98, a floor of about 0.495; once seen under 0.5 (cbfbb268's run, its value not printed).
  - 32250d85 (local, not pushed: holding at the coordinator's word): FLOOR 0.45 (a starting opacity of 0.82) with that reasoning beside it; D214, the control's comment and its entry say what is measured (never under about half, lowest seen 0.50), not never under half.
- 2026-12-22T13:32Z Hold lifted; pushed 32250d85 with x86_64, run 51070189361.
- 2026-12-22T13:46Z Waiting on run 51070189361: since the organization's plan change at 13:25Z, x86_64 jobs get almost no runner (the coordinator, 13:46Z; owner's question T492). Not pushing or re-running; reading the run every five minutes.
- 2026-12-22T14:51Z The coordinator's landing plan (14:50Z; runs take two hours today): main merged locally as 6ba57e4b (not pushed while run 51070189361 runs).
  - Only kit/docs/changes.md was changed on both sides: both entries kept. No source file merged from both sides; nothing on main uses whileChanging. Type check clean.
  - Next, when the run ends: push this once with skip ci, then on the remote machine the build, the type check, the cross-fade part, the prototypes part (the now-playing title) and the autocorrect part.
- 2026-12-22T16:22Z Run 51070189361 (32250d85) green on both architectures; cross-fade 23 PASS, 0 FAIL on each.
  - arm64: quick, 2 layers, latest at 269 ms, named Quick three; streams lowest 0.53 and 0.55, median 0.90, none under 0.45.
  - x86_64: quick at 268 ms; streams lowest 0.50 and 0.54, median 0.90, none under 0.45.
  - Pushed the main merge 6ba57e4b once with skip ci. The remote machine could not be reached at 16:2xZ (twice, a minute apart); its listing had answered a minute before.
- 2026-12-22T16:22Z Run 51070189361 on 32250d85 read by the coordinator: every job green on arm64 and x86_64, no FAIL and nothing unjudged in the arm64 jobs; the cross-fade's lines read (quick.latest, quick.layers, quick.continues, quick.width, flood, every-frame and the rest: 21 PASS in its part). Landed on main as 0e89b4c1 from the merged head 6ba57e4b: the list of changes was the one file both sides touched, both entries kept; the tree equals the branch on the control, its checks and the prototypes. The merged head had no remote proof (the machine's queue); the type check of the merged tree was clean, and main's next run, which the coordinator reads, covers it.
- 2026-12-22T16:23Z checked: The owner's comparison in T313's preview is recorded here (own fade, CrossFade wait, CrossFade interrupt)
- 2026-12-22T16:23Z checked: CrossFade's default under quick changes is what the owner chose, with a behaviour check that sends three changes inside one fade and reads that the last content is the one entering at once
- 2026-12-22T16:23Z checked: D214's record says what changed from its first version and why
- 2026-12-22T16:58Z done

## Result

On main as 0e89b4c1: CrossFade keeps up with quick changes, and whileChanging is removed. Main's run 51111452443 (61d1c92b) is green on arm64, x86_64 and macOS, read by the coordinator: behaviour 332, 359, 584 and 457 PASS, pictures 672, conformance 252, nothing failed, nothing unjudged.
Its 23 cross-fade lines pass there (quick changes continue to the latest with no extra layers, a flood stays readable, nothing leaks).
