---
id: T1803
title: Compositor: a picture within its time on a 5K screen too
status: in-progress
owner: t1729-handovers
area: kit
created: 2026-12-26
updated: 2026-12-28T02:38Z
blocked: Waits for a reading of the first cut on the laptop, which the Mac work takes.
parent: T1753
---

## Goal

The desktop's own part of a picture is to stay under 4.2 ms in 99 of 100 pictures, also with a 5K screen (the owner's direction of 2026-12-25: 120 pictures a second with headroom, also on a small machine with a 5K screen).

The speed trial with windows drawn on the graphics card (T1753) was read on both real machines on 2026-12-26. One of them keeps the target in every scene. The other does at 2560x1600, or nearly, and misses it at 5120x2880.

Example: three windows that draw all the time, on a 5K screen. The desktop lays them over each other in full, also the parts that another window covers, because the trial's windows do not say which part of them is opaque. Windows of our own apps do say so.

First to find out:

- what our own apps' windows cost, with their opaque content and their glass, instead of the trial's plain ones;
- how much of the time is the card working for the apps at the same moment;
- what the blur's steps cost there, and whether the first of them can start at half the size.

## Done when

- [ ] A page says where a picture's time goes at 5120x2880, from readings of real windows of ours, and ranks the cuts by what each would save
- [ ] The first cuts are built and read on both real machines by turns with the way before
- [ ] The desktop's own part is under 4.2 ms in 99 of 100 pictures at 5120x2880 with three windows and a blur, on both real machines, or the page says what stands in the way

## Log

- 2026-12-26T22:32Z started
- 2026-12-26T22:33Z first page written on kit/t1803-5k (frame-cost.md, last section): where the time goes and the cuts in order, from the trial's windows only. Readings of real windows of ours do not exist yet; a pack for them is proposed to kit-coordinator.
- 2026-12-26T23:32Z Trial pack for windows as ours is built (kit/t1803-pack 0631212e9): both pack jobs green (52023698219 aarch64, 52023707110 x86_64), desktop run 52019414486 green at 43314a1cf (only the trial's scripts changed since).
  - Seen to fail: with no opaque region said, the pack says the windows are not as meant.
  - Not run: the pack on a real card. Cut 1 is left out, not being a small change. Sent to the coordinator.
- 2026-12-26T23:32Z The second reading's packs are ready and with the two real machines: windows made as our apps make them against the trial's plain ones, by turns, at 5K, and each step of the card's work where there is a blur. No code before they are read.
- 2026-12-26T23:34Z Cut 1 is written as a plan on the page (kit/t1803-5k 5515b5f2a), with no code until the readings are in; the page and the trial's README (kit/t1803-pack 2441e826e) say that the trial's strips differ between its two screen sizes.
  - The plan's savings are pixel arithmetic, nothing measured.
- 2026-12-26T23:47Z Read the two machines' trials (figures by message only). Counted on a runner (gh-52026290133, passed): with cascaded windows as ours, all drawing, one strip blur fewer than windows each picture; only the front drawing, none; no steps shared.
  - Page: kit/t1803-5k 687f6af76. No code.
- 2026-12-27T01:07Z Third trial pack ready: kit/t1803-pack 1dda56f67, pack jobs 52033525057 and 52033530894 passed; desktop run 52030645762 green on 1b3b85724.
  - Cut 1 as a switch: still pictures at scales 1 and 2 show no visible difference (at most 4 of 255); movement not checked.
  - Not run on a real card. Sent to the coordinator.
- 2026-12-27T01:09Z The third pack is built, read and with both real machines' operators: windows as ours with the dock, only the front one drawing and all drawing, with the half-size step on and off by turns.
  - Still pictures with and without that step differ by at most 4 of 255. Movement is not compared yet.
- 2026-12-27T01:09Z From the coordinator, for the page when it is next edited: shimmer under movement is a condition of cut 1 and not a remark; if cut 1 wins on the cards, its first step is a moving check.
- 2026-12-27T01:22Z The third readings are in from both real machines (figures by message only).
  - The everyday scene, with one window drawing, meets the target in the middle on both; the slowest one in a hundred does not yet at the largest size. That is looked at first.
  - The blur's half-size step helps one of the two when all windows draw at once, and does nothing on the other. It waits, and keeps its condition: a check of pictures in movement.
- 2026-12-27T01:25Z The everyday scene meets the target in the middle on both machines; the slowest one in a hundred does not yet, and that is looked at first.
  - Read from the trial's files alone; the findings and the change proposed went to the coordinator.
- 2026-12-27T01:25Z The slowest pictures of the everyday scene on one of the two machines come in a fixed cycle, counted in pictures and not in time. So something is tidied up by a count. Which one, is looked for first in the readings that are there.
- 2026-12-27T01:27Z The long pass's cycle was read from the files against render passes and hand-overs counted from the code: neither gives one constant product, so no driver source was read. Told to the coordinator; the next pack waits for its word.
- 2026-12-27T01:30Z A fourth pack is being built on branch kit/t1803-stamps (not to land): each pass's processor and wall time, its calls to the card and render passes as counted, and the long passes set against the others. Both types are on the hosted stand-in.
- 2026-12-27T01:53Z The fourth pack is made for both types and was tried on the hosted stand-in: all five scenes measured, a planted call is counted, missing stamps are said. The calls counted there match those worked out from the code. Not tried on a card. Handed to the coordinator.
- 2026-12-27T02:06Z The fourth pack was read on both machines: the trial's reader cut a long answer and is repaired (branch kit/t1803-ask, with a check seen to fail on the old reader). What makes the slow pictures on each machine, and what is worth doing, went to the coordinator.
- 2026-12-27T02:33Z A fifth pack is made and tried on the hosted stand-in: each pass's core and clock, whether the whole speed was granted, and turns with a spare call after each pass. Not tried on a card. Handed to the coordinator.
- 2026-12-27T02:50Z The fifth readings were judged: the slow pictures are of two kinds on one machine and one on the other, the core-clock reading does not answer what it was meant to, and a spare call after a picture does not help. Sent to the coordinator with what is worth doing.
- 2026-12-27T02:58Z Cut 1 is written on kit/t1803-cut1 as it would land: what is behind a blur drawn at half size at once, alone and in the shared steps, off until the two are seen side by side; a step half_behind holds it against the full way, still and moving. A hosted trial job with planted faults is running; not read yet.
- 2026-12-27T03:21Z Cut 1's first trial job read on both architectures: red, mostly from faults in the new check itself (one bound set before any reading, an odd-screen case that never ran, a movement check over unblurred pixels, windows left over one another). Unit tests and clippy passed, and the existing blur steps passed with the switch off where they ran. Repaired, with five planted faults that each must fail their own line; running again.
- 2026-12-27T03:45Z Cut 1: with the half size on from the start the existing blur steps all pass, no tolerance changed; four planted faults were each caught by their own line. The pack that reads it on the two machines and the recordings of both ways are being built.
- 2026-12-27T04:00Z Cut 1: the new step passes as it stands and all five planted faults have been seen caught. A pack that reads it by turns with the way before, and recordings of both ways moving, are handed to the coordinator. It stays off by default until both machines are read and the two ways have been seen.
- 2026-12-28T02:38Z blocked: Waits for a reading of the first cut on the laptop, which the Mac work takes.
