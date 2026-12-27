---
id: T442
title: Motion across a stalled frame: an entering element barely moves while a leaving one jumps to its end
status: done
owner: t291-motion-round
area: kit
created: 2026-12-22
updated: 2026-12-24T05:07Z
---

## Goal

When the drawing stalls for more than about 100 ms in the middle of a roll of the animated number, the entering digit and the leaving digit do not agree on how much time passed: the entering one has moved about a third of the way the clock says, and the leaving one is charged the whole time at once in the next frame. For that frame and a few after it the place shows no ink: a blank digit.

Two captures, every frame recorded, on a loaded machine (T433's log):
- a stall of 112 ms: the entering digit is at 30% of its way with no ink 147 ms after its first frame; the leaving digit goes from 0.64 to gone in one frame.
- a stall of 170 ms: the entering digit at 26% of its way 215 ms after its first frame; the leaving digit drops from 0.685 to 0.034 in one frame.

It is not the control's hand-over, which T433 fixed. It is how motion's time is counted across a stalled frame, and it may touch every entering and leaving element, not only this control.

The first step is to find where the two clocks differ (our core or the renderer) before anything is changed.

## Done when

- [x] It is named where an entering element's time and a leaving element's time are counted, and why they differ across a stalled frame.
- [x] Both move by the same clock across a stall; a check with a stall made on purpose was seen to fail first.
- [x] The animated number's burst check judges its stalled repetitions again, with no known failure left.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-23T23:11Z assigned: t291-motion-round
- 2026-12-23T23:12Z started
- 2026-12-23T23:17Z Started on the first item: where the time is counted. Read in the renderer's source (the files are the same at main's pin): every motion runs on one clock, stepped once a frame by the time since the frame before; what a frame starts is then held back by how late that frame reached the screen.
  - The demonstration is on kit/t442-stall (a measurement, never lands): the drawing thread is held 150 ms at one chosen place (between two frames, inside a frame before its change, inside a frame before it is handed over), and every frame's motion is read back in milliseconds. A hosted job plays it.
- 2026-12-23T23:36Z First item, answer: an entering and a leaving element already run on the same clock across a stall. The blank digit comes from a third rule: the renderer removes a leaving element at once if the last drawn frame showed no ink of it.
  - Where time is counted. Our core counts none: it only plans each motion (kit/crates/core/src/motion.rs) and the backend hands the plan over. The renderer has one clock, stepped once a frame by the time since the frame before, 250 ms at most (frame/clock.rs, runtime_pods.rs).
  - A frame reads its time when it begins. If the stall falls inside a frame, that frame shows everything as it was before the stall, late, and the next frame charges the whole stall to everything. The captures' "entering at 30%, leaving at 0.64" is that late frame: both are about 60 ms into the roll.
  - The clock differs in one case only: what starts in the late frame itself is not charged for the stall, what was already running is. Entering or leaving makes no difference to it.
  - Why the place goes blank. An entering digit has no ink for its first 30%, about 60 ms. The number's queue counts 120 ms of wall time, so after a long stall it replaces that digit in the first frame that has caught up. By the clock the digit is then nearly whole, but its last drawn frame had no ink, so it is removed at once (end_unseen_exits in motion/unseen_presence.rs). The old digit has reached its end and the newest has no ink yet.
  - Measured with the drawing thread held on purpose, every frame read (hosted jobs gh-51461834393 and gh-51463349596, arm64; branch kit/t442-stall, never lands):
  - Stall of 150 ms with one square leaving, one entering and one already running: all three +151 ms in the same frame, whether the stall is between two frames or inside one.
  - Stall of 150 ms in the frame where the second square starts: that one +0 ms, the two already running +151 ms.
  - Number changed twice, 150 ms stall, entering digit not yet inked in the last drawn frame: blank in every repetition, 5 or 6 frames, about 82 ms.
  - The same stall one frame later, the digit drawn once with 0.06 ink: no blank in any repetition; the digit leaves normally.
  - By length, held after the fourth frame: no blank at 40, 50, 60, 70 and 80 ms (4 of 4 each), blank at 100 ms (4 of 4). From about 100 ms on, the queue's replacement falls in the first frame after the stall.
  - Not verified: the removal rule was read in the source and fits every case, but no trace line was printed from it. One of the 40 short repetitions could not be read. Nothing was measured on x86_64 or on a real display.
  - Way 1, my pick: in the renderer, a leaving element is removed as unseen only if it also has no ink at the pose it leaves from. The digit then leaves from where the clock has it, as in the case one frame later. A small patch on our fork; the look without a stall stays the same but for an element replaced in the very frame its ink begins.
  - Way 2: charge at most a frame or two for any stall. Nothing jumps, but every motion in the system ends later by the stall, the queue still counts wall time and the unseen digit is still removed. By my arithmetic about 3 thin frames remain.
  - Way 3: the number's queue waits until the entering digit has been drawn with ink. It needs a new report from the core to the app, and repairs this control only.
  - The waiting branches: way 1 touches no file of T760's branch or of T338's patch, and could share T338's pin move. Way 2 would change the timing of both after a stall, so their checks would be run again. Way 3 touches neither.
  - No repair has been started.
- 2026-12-23T23:47Z The coordinator chose the first way: a leaving element is removed as unseen only if it also has no ink at the pose it leaves from. The check comes first, seen to fail on today's pin.
- 2026-12-23T23:49Z The coordinator chose way 1, with these conditions: the check first, seen to fail on today's pin; then the patch; then a second check that an element which was never seen, and has no ink at the pose it leaves from, is still removed at once.
- 2026-12-23T23:54Z Way 1 is written on kit/t442-unseen-exit (35acc5ab3), from the sixth tree with pin h: the check (behaviour unseen-exit), the renderer's patch (proposed), and the number's burst check judging its stalled repetitions again.
  - The check holds the drawing thread for 150 ms on purpose, and also looks at three elements that must still go at once: no opacity of its own, inside something with none, removed before its entrance has ink.
  - One hosted job runs it on the pin as it is, with the patch, and with a fault put in (gh-51467939617).
- 2026-12-24T00:43Z Correction: the first patch does not repair the fault, and the place I named for it was wrong.
  - The job on 35acc5ab3 (arm64, gh-51467939617): on the pin the new check fails in 3 of 3 repetitions, as it should. With the patch it fails the same way, twice. The other four cases pass.
  - A fault that let nothing faded go in that rule (end_unseen_exits) changed nothing either, so the digit does not go there. I had read that in the source and not seen it.
  - Read now: the commit that removes an element asks the same question first (retire_removed_nodes, with the flags of collect_unseen_gone_cold) and unmounts it before that rule runs. The digit is missing from the first frame after the hold, which fits. Still to be seen in a run.
  - The patch is written again so that both places ask one question (shows_by_now). The next job writes down which place lets each element go.
  - That job also stopped at its limit of 45 minutes, in lock-screen; the next one is split.
- 2026-12-24T00:44Z The second version of the patch is pushed (dd1a7e133). Hosted job gh-51475802540 builds it (arm64), runs the new check twice and once with a fault, writes down which place lets each element go, then plays the animated number quiet and loaded. I am waiting for it, 45 minutes at most.
- 2026-12-24T01:04Z The second version of the patch repairs the fault (dd1a7e133, arm64, gh-51475802540).
  - With a hold of 152 ms the place is never blank, in 6 of 6 repetitions, and the digit leaves from 0.97 of its ink. The trace names the commit as the place that decides.
  - The animated number on a loaded machine: never blank in both streams, twice, with the screen standing still for up to 427 ms. On a quiet one: 44 passed, twice.
  - Not shown yet: that the case for an element with no ink yet (.early) can fail. With the fault in both places it still passes. Read, not seen: the scene has a rule of its own under this one. The next job looks at that path and switches it off too.
  - Seen beside it, not from this change: animated-number.exit-window says FAIL on a loaded machine when no frame was drawn in the stretch it judges (3 of 4 loaded runs).
  - Two jobs are started for the other parts with the same patch. I am waiting for them, 45 minutes at most.
- 2026-12-24T01:15Z The first of the two jobs (gh-51478868883) stopped on a mistake in my script, before the faults and the parts were run; it says nothing about the patch. Started again as gh-51480695588, 45 minutes at most. The second, gh-51478895280, goes on.
- 2026-12-24T01:23Z animated-number.exit-window is mended, as the coordinator asked: UNJUDGED when no frame of the leaving digit was drawn in the stretch it judges and the two around it are over 30 ms apart. Tried on eight rolls outside the app, one of them recorded on a loaded machine: a fade that comes too early, a digit that goes too early and ink that stays too long still FAIL. Not run in the app yet, and not pushed while the jobs run.
- 2026-12-24T01:24Z The second job is green with the patch (gh-51478895280, dd1a7e133, arm64), nothing failed and nothing unjudged: prototypes 288, prototypes-settled 19, canvas-reload 16, live-query 4, table-edit 28, lists 115, list-ends 40, list-top 8, lock-screen 41. The first (gh-51480695588, with the faults) is still running.
- 2026-12-24T01:48Z The other parts are green with the patch (dd1a7e133, arm64), in two jobs. gh-51480695588: main 136, menus 46, tables 52, desktop 73, motion-set 144, cross-fade 36, fade 45, switch 16, settled 24, dialogs 10, bar-center 16, menubar 18, shell 21. The nine of gh-51478895280 are above.
  - That job is red for one reason: the case .early still passes with the faults in. My reading was wrong again: the scene's rule for an entrance not yet played is not what lets it go; with that rule off too it goes at once.
  - The cases .clear and .inside do fail with the fault, so an element that was never seen and has no ink is held by a check that can fail.
  - Read now, to be seen in a run: the scene also ends an exit whose own look is under one visible step, and .early leaves with no ink at all.
  - kit/joint-g0 (b94bf98f0) is merged, one conflict in the table of kit/docs/ci.md, both rows kept; types clean (d05af0251).
  - The last job, gh-51485756373, switches that rule off, and runs the number quiet once and loaded four times with the mended exit-window, and menu-exit. I am waiting for it, 45 minutes at most.
- 2026-12-24T01:53Z gh-51485756373 did not build, and says nothing about the patch: since the merge our backend names one more crate of the renderer (rune-window), and my script had an old list of them. The recipe in kit/patches/rune/README.md already had it. The script now reads the list from kit/Cargo.toml. Started again as gh-51486475039, 45 minutes at most.
- 2026-12-24T02:22Z checked: It is named where an entering element's time and a leaving element's time are counted, and why they differ across a stalled frame.
- 2026-12-24T02:22Z checked: Both move by the same clock across a stall; a check with a stall made on purpose was seen to fail first.
- 2026-12-24T02:22Z Ready for the pin. The branch is kit/t442-unseen-exit at d0f238e25; its patch file is final: kit/patches/rune/proposed/unseen-exit-has-ink-by-now.patch, against 5a8a5e42.
  - The last job is green (gh-51486475039, arm64, on d05af0251; after it only a comment and the README's note changed): animated-number 44 on a quiet machine, menu-exit 22, unseen-exit 5.
  - On a loaded machine, four runs: no FAIL. Never blank in both streams each time, with the screen standing still for up to 304 ms. exit-window gave no verdict in three and passed in one.
  - The case .early can fail: it does when the patched rule and the scene's rule for an exit too faint to see are both off, and either one alone holds it. The check's text and the README say so.
  - On the first item: entering and leaving are counted by the same clock and did not differ. What differed was that a digit blank in the last frame was let go in the commit that removed it, whatever ink it had by then.
  - The third item is not ticked: the stalled repetitions are judged again and pass with the patch, but on a pin without it they fail, and so does unseen-exit.stood-still. The branch has to land in the same commit as the pin.
  - Not run with the patch: x86_64, macOS, pictures, the crates' own unit tests.
- 2026-12-24T02:35Z The coordinator takes kit/t442-unseen-exit (d0f238e25) into the seventh joint tree. It lands in the same commit as the next renderer pin (i), and the README's three mentions change with it. Nothing is being worked on here; x86_64 and macOS are read in the tree's full run.
- 2026-12-24T03:52Z blocked: Finished; waits for the coordinator's next renderer pin (i), in whose commit kit/t442-unseen-exit (d0f238e25) lands.
- 2026-12-24T05:05Z checked: Checked by the coordinator and on main.
- 2026-12-24T05:05Z On main in dddecefba; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
- 2026-12-24T05:06Z checked: The animated number's burst check judges its stalled repetitions again, with no known failure left.
- 2026-12-24T05:06Z On main: the landing run (51506102329) read for this task, on arm64 and x86_64. All five cases of unseen-exit pass, and both streams of the animated number are never blank; exit-window gave a verdict and passes.
  - The screen did not stand still for more than 52 ms in that run. The stalled repetitions were judged and passed in the loaded runs of gh-51486475039, up to 304 ms, with the same check and the same patch.
  - The macOS job of that run is green; it is not where these checks run.
- 2026-12-24T05:07Z done

## Result

On main in dddecefba: an element that leaves is let go as unseen only if it has no ink by now, so a digit is never blank after a stall. Kit run 51506102329 and desktop run 51506106486, read job by job. Long stalls were tried on a loaded machine (gh-51486475039).
