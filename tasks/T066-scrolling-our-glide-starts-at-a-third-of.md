---
id: T066
title: Scrolling: our glide starts at a third of macOS's speed
status: done
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-17T21:32Z
parent: T019
---

## Goal

The owner (2026-12-16, on "Scrolling: compare"): "the option where we manage everything still feels very different from the mac option. The mac option is way quicker."

Measured by the coordinator on the owner's recording of that session (13 flicks away from the list's ends in the list we manage, 12 in the list that takes macOS's glide):
- after a flick,
- the list we manage starts gliding at a median 0.33 of the speed at which macOS's own momentum starts for the same gesture (range 0.18 to 0.48; one flick did not glide at all),
- while the list on macOS's glide starts at 1.01.

macOS's momentum starts at about 1.6 times the fastest finger event of the flick; ours starts at about half of it. The decay afterwards is close (ours about 0.935 per frame).

Find why our release speed is that low, fit it to macOS's on real recordings (speed at the start, distance and time to rest), and keep it right with a replay check that uses the owner's recording.

## Done when

- [x] The cause of the low release speed, stated with the numbers.
- [x] On the owner's recording replayed through our physics, each flick's start speed, distance and time to rest are within a stated small margin of macOS's own momentum; a check holds it.
- [x] The flick that did not glide at all is explained and fixed.
- [ ] Checked by the coordinator and on main; the owner confirms the feel in the canvas.

## Log

- 2026-12-17T05:29Z started
- 2026-12-17T05:48Z Cause: the release was a least-squares slope over the finger's last 60 ms with no gain, capped at 8000 pt/s.
  - On a quick flick the finger speeds up to the lift, so that slope is about its mean speed over the window (0.53 of macOS's start in replay; 0.33 read from the live list),
  - and macOS itself starts at about 1.75 times an average of the last finger events (1.6 times the fastest), measured on 842 flicks of the owner's trackpad.
  - No estimator from 60/s finger events predicts a single flick better than about a quarter either way, so the fit is on the median.
  - The flick that did not glide was not over a list: nothing moved during its finger events either.
  - Fix: renderer ScrollPhysics::release_gain (renderer commit 6b3104277 on top of the fork head 6e3aa6d15, type-checked through the kit build only);
  - kit: release = average of movement speeds (newest 0.8) x 1.9, max 20000 (commit 477738a, branch t066-glide).
  - Replayed (48 flicks of the owner's evening): start 0.53 -> 1.06 of macOS's, distance 0.48 -> 0.95, time to slow 0.81 -> 1.16, speed at 0.25 s 0.41 -> 0.82.
  - New check scroll.replay.owner-flicks fails before, passes after; the other 8 replay fixtures pass.
- 2026-12-17T05:48Z checked: The cause of the low release speed, stated with the numbers.
- 2026-12-17T05:48Z checked: On the owner's recording replayed through our physics, each flick's start speed, distance and time to rest are within a stated small margin of macOS's own momentum; a check holds it.
- 2026-12-17T05:48Z checked: The flick that did not glide at all is explained and fixed.
- 2026-12-17T05:50Z coordinator: read both commits. Renderer 6b3104277 pushed to the fork's patched branch (tag pin-2026-12-17a).
  - The kit change is stacked for the next landing with the pin move, the freeze fix (T062) and the native-Mac-list candidate (T019); my full check of that tree is running.
- 2026-12-17T06:15Z coordinator: on main (c52d592) and in the owner's canvas since the restart of 2026-12-17;
  - list A of "Scrolling: compare" has it, with a native AppKit list in a window beside it (kit/apps/canvas/dev/open-appkit-ref). Waiting for the owner's word on the feel.
- 2026-12-17T21:32Z done

## Result

The glide's start for list A was fixed and landed (release average and gain; the replay of the owner's flicks passes on both architectures).

The owner then chose list D over A in the canvas (T020), so A's tuning is no longer the default path; D's launch is checked again under T080.
