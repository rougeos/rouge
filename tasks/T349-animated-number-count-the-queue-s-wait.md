---
id: T349
title: Animated number: count the queue's wait in drawn time, not app time
status: in-progress
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-22T05:00Z
---

## Goal

The animated number's queue counts its wait in app time, and the screen can run late.

Seen twice in the frame data of T283's runs (2026-12-21): the app spaced a place's rolls 120 ms apart as settled with the owner, but a loaded machine drew them 80 ms apart (commits reached the screen about 40 ms late), or drew frames every 20 to 50 ms. In a burst of changes faster than the queue's wait, each roll had barely begun when the next replaced it, and the place read nearly empty for a few frames.

On a machine that keeps its frames this does not show. On a loaded one it does, and the check for it is unjudged there.

What it takes: the component (or a hook under it) learns when a roll was actually first drawn, from a frame signal of the core, and counts the wait from that.

## Done when

- [ ] The queue's wait is counted from when the previous roll was first drawn; the burst check passes judged on a runner that draws late, with no timing precondition

## Log

- 2026-12-21T13:49Z What it takes, from the animated number's agent: the backend already knows when a committed batch is first drawn (its frame callback). The core would send the app a 'drawn' notice carrying the commit's sequence number, as an event or a promise per commit, and the queue would wait from that notice. Nothing specific to the renderer shows in the interface: only 'this commit is on screen'.
- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-22T04:59Z assigned: framework agent
- 2026-12-22T05:00Z started
