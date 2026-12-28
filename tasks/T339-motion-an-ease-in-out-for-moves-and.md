---
id: T339
title: Motion: an ease-in-out for moves and sizes (the resolver turns every curve into a spring)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-21
updated: 2026-12-28T02:39Z
---

## Goal

Found in the now-playing round (T313, 2026-12-21): the owner asked for the panel's growth to be "more snapping (shorter total time, and strong curve to ease in and out)".

The style resolver turns any cubic-bezier that stays inside 0..1 into a spring, and a spring only eases out. So a move, a size or a scale cannot ease in and out today; only a curve that leaves 0..1 is played exactly as a timed curve. The core already plays timed curves exactly: the limit is in the resolver alone.

The round uses a curve with a hair of overshoot as a stand-in, so that the owner can judge the motion. This task gives the framework a real way to say it.

## Done when

- [ ] A stated way (a class or a named ease) for a move, size or scale to ease in and out, played exactly as a timed curve; what happens when it is retargeted mid-way is decided and written down (a spring carries its speed, a timed curve does not)
- [ ] A behaviour check that reads the place over the frames and sees the slow start; docs in the motion page
- [ ] T313's stand-in replaced by it

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-28T02:39Z assigned: kit-coordinator
