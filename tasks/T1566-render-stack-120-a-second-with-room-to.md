---
id: T1566
title: Render stack: 120 a second with room to spare, on an M1 and with a 5K screen (the desktop's and the framework's layers)
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T22:42Z
---

## Goal

The owner, 2026-12-25, to the Mac coordinator, who passed it on: "Let's make sure we have an agent working on optimizing every layer of the render stack. Our goal is consistent 120hz, with headroom, even on something like M1, even with a 5k display attached. We're not aiming for macOS level performance, we're aiming to smoke it out the water."

This task holds the framework's and the desktop's layers together. T1565 has the Apple layers (the graphics card's driver, the screen's, the kernel). T274 has the system's (who gets the processor, the disk and the memory).

The layers here, each with an agent of its own:

- The blur, made again in every frame: T1563.
- The compositor's frame without any blur: what it draws, how much of it nobody sees, and when the screen could show an app's picture with no drawing of ours at all.
- An app's own frame, from the change in React to the picture handed over.
- Several screens: today the desktop draws only one, so a 5K screen beside the laptop's own shows nothing. That is T985, and it no longer waits for the clipboard's two tasks.

The rule for all of them: first a reading, then a list by what each change saves, then one change at a time with its reading before and after.

The number for the room is the coordinator's proposal: under half of a refresh, 4.2 ms, for the desktop's own part. The first readings may move it, and the reason is then written here.

## Done when

- [ ] Each layer of ours has its cost read apart, on both real machines and at the size of a 5K screen: the compositor's frame without blur, the blur, an app's own frame
- [ ] A ranked list of what to cut, each with its reading and what it saves, agreed with the Mac and the OS coordinators
- [ ] On an M1, at its own screen and with a 5K screen beside it: a drag, a scroll, an animation and a video behind a translucent window each keep 120 pictures a second for a minute, and none is late
- [ ] Room left, by a number fixed before the work: the desktop's own part of a frame stays under half of a refresh at 120 a second, in 99 of 100 frames
- [ ] Checks in the runs hold the counts (steps, pixels, passes) that need no real card, so that a cost cannot grow unseen
