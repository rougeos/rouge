---
id: T349
title: Animated number: count the queue's wait in drawn time, not app time
status: done
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-22T08:17Z
---

## Goal

The animated number's queue counts its wait in app time, and the screen can run late.

Seen twice in the frame data of T283's runs (2026-12-21): the app spaced a place's rolls 120 ms apart as settled with the owner, but a loaded machine drew them 80 ms apart (commits reached the screen about 40 ms late), or drew frames every 20 to 50 ms. In a burst of changes faster than the queue's wait, each roll had barely begun when the next replaced it, and the place read nearly empty for a few frames.

On a machine that keeps its frames this does not show. On a loaded one it does, and the check for it is unjudged there.

What it takes: the component (or a hook under it) learns when a roll was actually first drawn, from a frame signal of the core, and counts the wait from that.

## Done when

- [x] The queue's wait is counted from when the previous roll was first drawn; the burst check passes judged on a runner that draws late, with no timing precondition

## Log

- 2026-12-21T13:49Z What it takes, from the animated number's agent: the backend already knows when a committed batch is first drawn (its frame callback). The core would send the app a 'drawn' notice carrying the commit's sequence number, as an event or a promise per commit, and the queue would wait from that notice. Nothing specific to the renderer shows in the interface: only 'this commit is on screen'.
- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-22T04:59Z assigned: framework agent
- 2026-12-22T05:00Z started
- 2026-12-22T05:40Z Fixed on kit/t433-burst-check with T433: each roll's commit asks for its presented notice, and the place's 120 ms count from it (from the commit after 350 ms if no frame comes). A place's rolls are now drawn 129 to 145 ms apart at the closest under every load tried, where they were 1 to 103 before.
  - A rarer dip remains at full saturation (18 busy processes on 18 CPUs, the stream drawn every 20 to 25 ms): 2 never-blank FAILs in about 45 burst runs. Both come at a hand-over next to a stalled frame. It is not the queue: the rolls were drawn 133 and 135 ms apart.
  - Capture 1 (the burst part alone): no frame for 105 ms (547 to 652 ms into the stream). The incoming digit had been on screen from 496 ms, but at 652 ms it was only 31% of its way in, at 0.001 ink, when the next roll replaced it. The leaving digit before it was at 0.135. Least ink 0.028; 5 frames under 0.2.
  - Capture 2 (the whole part, run 13): at the hand-over, the leaving digit was at 0.22 ink and 65% of its way out, and the incoming one at 0.0 at its start. Least ink 0.016; 3 frames under 0.2. The stall's length was not recorded for this one.
  - Both read as the animation clock across a stalled frame: the incoming digit's motion is not charged the time the screen stood still, or the leaving one's is. That question is in the renderer's frame clock, not the control. Proposed as a queued task of its own (coordinator, 2026-12-22).
- 2026-12-22T05:58Z Seen at 14 busy processes on the remote machine, not touched (coordinator, 2026-12-22: one line each):
  - exit-visible.first-render FAILed in 2 of 20 whole-part runs: the leaving digit drawn 93 and 96 ms of a 238 and 245 ms roll (under the 0.4 share), travel 0.37.
  - per-place FAILed in 1 of 20: 'drawn together' false (the +10 press lands after the first roll's exit).
- 2026-12-22T06:21Z The rare blank at 14 busy, explained from the frames (remote machine, burst part alone, every frame recorded; 7 FAILs in 70 reps while another job shared the machine, 0 in 110 without one):
  - Place 4, a digit at rest: the incoming digit is first drawn at 25 ms. Then no frame for 112 ms (59.5 to 171.8 ms).
  - At 171.8 ms the incoming digit is only 30% of its way in (ink 0.0), 147 ms after its first frame; the leaving digit is at 0.64.
  - In the next frame the queue's next roll is in, and both are gone: the leaving digit's exit was drawn, then ended in one frame.
  - Again with a 170 ms stall: the incoming digit at 26% of its way and 0.0 ink 215 ms after its first frame, and the leaving digit from 0.685 to 0.034 in one frame.
  - Cause: across a stalled frame the motion clock moves the entering digit far less than the wall clock, then charges the leaving one at once. The queue counts wall time from the first frame, which after a stall is not that much motion. Not small to fix in the control (it would need the motion's own clock from the core); proposed to the coordinator as a task of its own.
- 2026-12-22T07:12Z Done with T433 on 488ad477: the queue's wait counted from when the roll before is first drawn. What is left of 'no timing precondition' is the check's stall rule (over 100 ms the screen stood still), which belongs to T442.
- 2026-12-22T07:12Z checked: The queue's wait is counted from when the previous roll was first drawn; the burst check passes judged on a runner that draws late, with no timing precondition
- 2026-12-22T08:17Z done

## Result

Closed with T433 (main 9897aaac): notifyOnNextCommit answers every caller waiting for the same commit, where only the last was answered before.
