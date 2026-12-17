---
id: T066
title: Scrolling: our glide starts at a third of macOS's speed
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-17T05:29Z
parent: T019
---

## Goal

The owner (2026-12-16, on "Scrolling: compare"): "the option where we manage everything still feels very different from the mac option. The mac option is way quicker." Measured by the coordinator on the owner's recording of that session (13 flicks away from the list's ends in the list we manage, 12 in the list that takes macOS's glide): after a flick, the list we manage starts gliding at a median 0.33 of the speed at which macOS's own momentum starts for the same gesture (range 0.18 to 0.48; one flick did not glide at all), while the list on macOS's glide starts at 1.01. macOS's momentum starts at about 1.6 times the fastest finger event of the flick; ours starts at about half of it. The decay afterwards is close (ours about 0.935 per frame). Find why our release speed is that low, fit it to macOS's on real recordings (speed at the start, distance and time to rest), and keep it right with a replay check that uses the owner's recording.

## Done when

- [ ] The cause of the low release speed, stated with the numbers.
- [ ] On the owner's recording replayed through our physics, each flick's start speed, distance and time to rest are within a stated small margin of macOS's own momentum; a check holds it.
- [ ] The flick that did not glide at all is explained and fixed.
- [ ] Checked by the coordinator and on main; the owner confirms the feel in the canvas.

## Log

- 2026-12-17T05:29Z started
