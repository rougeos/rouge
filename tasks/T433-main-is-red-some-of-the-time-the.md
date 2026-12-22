---
id: T433
title: Main is red some of the time: the animated number's burst check
status: done
owner: framework agent
area: kit
created: 2026-12-22
updated: 2026-12-22T08:17Z
---

## Goal

Main's framework run is red on one check that fails some of the time: animated-number.burst.never-blank.

Seen twice on 2026-12-22: main's run 50969466874 (arm64, least ink 0.069, three frames in a row with a place under 0.2) and a branch's run on x86_64 (0.071). Other runs of the same hour pass it, and on some the check stands aside as unjudged (a loaded machine).

In the failing case the stream was drawn every 18.9 ms with a place's rolls 101 ms apart: just inside what the check accepts as a fair machine. So either the control really leaves a place nearly blank for about 57 ms when frames come a little late, which a person would see, or the check's bounds for a fair machine are a hair too wide.

A check that fails main some of the time is a fault either way: it hides the next real failure.

## Done when

- [x] The cause named with a measurement: the control's fault under late frames, or the check's bound; reproduced on the remote machine, not guessed.
- [ ] Fixed where the fault is (the control, failing first; or the bound, with the readings that justify it), and the check passed 20 times in a row under the load that failed it.
- [ ] Checked by the coordinator and on main; main's run green.

## Log

- 2026-12-22T04:42Z started
- 2026-12-22T04:59Z The likely cause was already written down: T349, from the animated number's own design round. The queue counts its wait in app time; on a machine that draws late each roll has barely begun when the next replaces it. The check's stand-aside rule for a loaded machine was the stopgap, and the two failures fell just inside its bound. The framework agent confirms it with one measurement and fixes it as T349 (the wait counted from the drawn frame), or sends a stopgap on the bound first if that is more than a day.
- 2026-12-22T05:00Z Cause measured on the remote machine (burst part alone, every frame recorded, 0 to 24 busy processes on 18 CPUs): candidate (a), as T349 describes.
  - The drawn wait between a place's rolls falls short of the queue's 120 ms by the commit-to-screen delay: median 107 ms unloaded, 105 ms at 14 busy; almost no hand-over reaches 120 ms drawn.
  - The incoming digit's opacity at the hand-over, by drawn wait: 90 to 100 ms, 0.21; 100 to 110, 0.38; 110 to 120, 0.47; 120 and over, 0.55.
  - At 18 busy processes, places fall to 0.0 to 0.14 ink for 2 to 12 frames; the check stands these aside as unjudged today.
  - Main's arm64 failure has the same shape: the incoming digit at 0.21 opacity, replaced by one at 0.
  - Fix: T349's, in the control, on this branch (the core's presented notice already exists).
- 2026-12-22T05:10Z Fix: the queue counts its wait from when the roll before is on screen (T349), from the core's presented notice; a check of the remote machine at a full load (18 busy processes on 18 CPUs):
  - Before: a place's rolls drawn 1 to 103 ms apart at the closest, places at 0.0 to 0.14 ink.
  - After: drawn 129 to 144 ms apart at the closest under every load; of 32 burst runs at full load, one dipped (0.03 ink), with the screen frozen 105 ms in the middle of a roll.
  - The never-blank check now judged on any machine (no timing precondition); running it on the control before the fix, then 20 times on the fix.
- 2026-12-22T05:37Z The full kit run on 763745b6 passed on arm64: run 50978472744. Asked for x86_64 too, since main failed on both.
  - The control before the fix with the check judged, the whole part at 18 busy processes: 3 of 3 FAIL (least 0.0 to 0.07).
  - The fix at 18 busy (stream drawn every 20 to 25 ms): 15 of 16 never-blank PASS before the coordinator moved the bar to the 14-busy load; the one FAIL had a frame stall at a hand-over (least 0.016).
  - animated-number.per-place fails often at full load, before and after the fix (the +10 press lands late); left alone.
- 2026-12-22T05:53Z At 14 busy processes (the pace main failed at, 18 to 21 ms), the fix gave never-blank 14 PASS in 15 runs, not 20 of 20; told the coordinator and waiting for its answer.
  - The FAIL (run 14) is not a queue hand-over: rolls 144 ms apart; at place 4, a digit at rest, only the incoming digit drawn at 0.0 ink for 5 frames, and no leaving digit drawn at all.
  - Also seen at that load, not part of this change: exit-visible.first-render FAILed twice in 15, and per-place once.
- 2026-12-22T05:53Z The hand-over fix is written (a place's 120 ms now counts from the frame that was presented): under load its hand-overs are drawn 129 to 145 ms apart, from 1 to 103, and the check that failed 3 times of 3 fails once in 15.
  - The one failure left is another shape: a digit that was at rest shows only its incoming digit at zero ink for five frames, with no leaving digit drawn. A person would see a blank place.
  - The coordinator's ruling: measure before touching the check's bound. Up to 40 minutes with every frame and the control's own account of each place recorded, to tell an exit that was never made from one that ended too early. If the shape does not show again, the hand-over fix lands as it is and the rare shape becomes its own task.
- 2026-12-22T05:58Z At 14 busy, 20 whole-part runs on the fix: never-blank 19 PASS, 1 FAIL (run 14). Now recording every frame, with the control's own account of each change of a place, for up to 40 minutes at 14 busy, to explain run 14's shape (coordinator's choice).
- 2026-12-22T06:21Z Head 763745b6; full run 50982622469 passed on arm64 and x86_64. The rare shape of run 14 is explained in T349's log: a stalled frame during an incoming roll, the motion clock moving the incoming digit far less than the wall clock. Reported to the coordinator for landing as it is; nothing more committed.
- 2026-12-22T06:21Z checked: The cause named with a measurement: the control's fault under late frames, or the check's bound; reproduced on the remote machine, not guessed.
- 2026-12-22T06:22Z The measurement is back. The blank digit left after the hand-over fix is not the control's: the leaving digit was made and drawn, and after a stall of 112 or 170 ms in the drawing it jumped to its end in one frame while the entering digit had moved a third of its way.
  - It showed 7 times in 70 repetitions while other jobs ran on the machine, and 0 in 110 without them.
  - It is its own task (T442). The coordinator's ruling: no more hunting here; the check tells a stalled repetition from the others, reports a blank in a stalled one as a known failure of T442 and never as a pass, and the hand-over fix lands on its next run.
- 2026-12-22T06:31Z 488ad477: each stream is played 3 times; a repetition with the screen still over 100 ms inside the stream is told apart (KNOWN as T442 if it shows a blank, PASS if not); a blank in any other repetition is a FAIL; under half free of a stall is UNJUDGED.
  - The threshold from the readings: repetitions that passed whole had stalls up to 95 ms; the unexplained blanks came after 105, 112 and 170 ms.
  - Remote machine, the part once: at no load all PASS (stalls 28 to 44 ms); at 18 busy, never-blank UNJUDGED for both streams (stalls 107 to 189 ms), the rest PASS but per-place. Full run going.
- 2026-12-22T06:58Z Run 50991570709 on 488ad477 (arm64 and x86_64): never-blank PASS on both streams on both architectures, every repetition judged (stalls 30 to 52 ms).
  - Shard 1 on arm64 failed in the prototypes' corners check (act: target declined action 'click' at revision 6), a screen with no animated number; the same shard passed on x86_64. Rerunning the failed jobs.
- 2026-12-22T07:12Z Ready to land: head 488ad477, run 50991570709 passed on arm64 and x86_64 (arm64's shard 1 passed on its rerun; it had failed once in the prototypes' corners check, unrelated). never-blank PASS on both streams on both architectures, every repetition judged. Sent to the coordinator.
- 2026-12-22T07:12Z checked: Fixed where the fault is (the control, failing first; or the bound, with the readings that justify it), and the check passed 20 times in a row under the load that failed it.
- 2026-12-22T07:12Z unchecked: Fixed where the fault is (the control, failing first; or the bound, with the readings that justify it), and the check passed 20 times in a row under the load that failed it.
- 2026-12-22T07:12Z Item 2 is left for the coordinator: it asks for 20 of 20 at the load that failed, and at 14 busy it was 19 of 20 before the stall rule. The coordinator set the landing bar as the stall rule plus one full run, which is met.
- 2026-12-22T07:12Z Ready on its branch (head 488ad477, run 50991570709 green on both architectures after one retry for the click fault of T440): never-blank passes on both streams, all three repetitions judged, on arm64 and x86_64.
  - Not landed yet: the branch's run judged the new control on the renderer's old pin. Main has moved the pin since, and a timing check is what a pin can move. It lands on a run of the merged tree, after the apps-as-packages move.
  - T349 closes with it: nothing of its queue work is left.
- 2026-12-22T07:38Z Merged origin/main (a23c79a5, T244 stage 2) into kit/t433-burst-check and added the Note to kit/docs/changes.md. Pushed head 82e6710c, marked [x86_64], for the full run on both architectures. Told t042-rebase the merged head.
- 2026-12-22T08:17Z done

## Result

On main as 9897aaac (2026-12-22), from kit/t433-burst-check 82e6710c on run 51002092008, green on both architectures.

Read by the coordinator: animated-number.burst.never-blank PASS in behaviour-3 on arm64 and on x86_64, with the burst's other three lines.

The cause was the control's: its queue counted from the commit and not from the frame that showed the roll. It now waits for the notice that the commit is on screen, and a place's rolls are drawn at least 120 ms apart.

Left open on purpose: item 2 asked for 20 of 20 under the load that failed; the landing bar was the stall rule plus one full run, which is met. A frame the screen never shows is T442.
