---
id: T610
title: System values: the player's position and length
status: in-progress
owner: t258-painter
area: kit
created: 2026-12-23
updated: 2026-12-23T03:34Z
---

## Goal

The bar's now playing panel (T555, step 3) has a row with the position in the track and its length, as the owner settled it in the prototype (T194). The system value player.current (T587) carries neither, so the running bar cannot draw that row.

The player family gains them: the track's length where the player gives one, and the position as a point in time (the position read, when it was read, the rate, whether it is moving), so that the bar advances it by itself and the helper never polls.

The bounds of T587 stand: nothing read on a timer, each read within 2 s, values cleaned and clamped (a length or position that is negative, absurd or not a number is 'unknown', never passed on), at most ten lines a second, 0 wakeups at rest.

A player with no length (a stream) or that does not answer for its position gives 'unknown' for it, and the bar then shows the player's name in that row.

## Done when

- [ ] A short design read by the coordinator before it is built: the fields and their states, what is read and when (a track change, a state change, a seek), and the bounds
- [ ] The helper gives length and position so; the stand-in player can seek, stream and lie; checks for each, 0 wakeups at rest kept
- [ ] The package's source and README have the fields, with an example that advances the position in the app
- [ ] changes.md has its entry, and the apps' coordinator is told

## Log

- 2026-12-23T03:34Z The short design is sent to the coordinator, and the field names are agreed with t194-overlays:
  - length: seconds or null.
  - position: {seconds, rate}, seconds as of the line's writing and rate 0 when not moving. In the package it becomes {seconds, rate, at}, where at is the app's performance.now() stamped as the line arrives, so no clock crosses processes.
  - Position is read at the first read, at a track change, a state change and a rate change. A Seeked signal is taken without a read.
  - At most one Position read in flight per player, and a seek storm is held to ten lines a second.
  - The stand-in learns to seek, to stream and to lie.
