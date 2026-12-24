---
id: T1346
title: Now playing: the running helper keeps up when many players change at once on a slow computer
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T08:49Z
parent: T1287
---

## Goal

Found by T1287, whose repair is for a helper that starts. This is the helper that already runs.

On a computer held to two processors, 31 players that change without a pause send more than the helper reads. It falls behind: a new player was shown 8 seconds after the others had stopped (gh-51540790213). On four processors it was 0.11 seconds.

No real person has 31 players. But one app that misbehaves must not make the menu bar's player wrong or slow for all the others.

## Done when

- [ ] The running helper shows a player that starts while 31 others change at full speed within 2 s, on two processors, while they go on, in 40 rounds of 40; the old code fails there
- [ ] What waits for the helper on its way stays small and does not grow with time, measured over 60 s on two and on four processors
- [ ] A player that changes as often as a real one does is shown as quickly as before, and at rest nothing wakes the helper
