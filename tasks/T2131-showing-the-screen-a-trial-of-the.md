---
id: T2131
title: Showing the screen: a trial of the drawing half
status: in-progress
owner: t1927-agents-desktop
area: kit
created: 2026-12-27
updated: 2026-12-27T16:45Z
parent: T2057
---

## Goal

An app in a sandbox is to show the screen or one window to others, picked by the person (T2057). The base's half was tried on 2026-12-27 with a made-up picture. This is the other half: the compositor draws the picture and hands it on.

The trial is thrown away. It answers what the plan only guesses: the cost of a second picture beside the screen's own at 120 Hz, and whether a browser in its sandbox can read a buffer that the compositor made.

The piece that draws one window alone is the same that an agent's own desktop needs (T1927), so it is written once.

## Done when

- [ ] What a second picture costs is read for a window and for a whole screen, as a copy of the finished frame and drawn again, at 4K, with and without a full screen of work, and what the screen's own frames lose by it
- [ ] The browser reads a picture whose buffer the compositor made, or it is said why it ends in plain memory
- [ ] How a picture ends, for each way it can end, has a check of its own that was seen red
- [ ] The page T2057 rests on says which of its guesses held; the trial's code is on a branch that never lands, with what of it can be kept

## Log

- 2026-12-27T16:40Z assigned: t1927-agents-desktop
- 2026-12-27T16:41Z started
- 2026-12-27T16:45Z The trial has begun, on a branch that never lands (kit/t2131-shown-trial).
  - The plan went to the coordinator: the picture is drawn after the screen's own frame, the compositor makes and keeps the buffers, and a small process of its own speaks PipeWire.
  - First comes the mechanism with a reader of our own, and the check of how a picture ends.
