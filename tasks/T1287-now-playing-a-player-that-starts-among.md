---
id: T1287
title: Now playing: a player that starts among three busy ones is sometimes never shown on a slow machine
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T06:38Z
---

## Goal

Found by the trials of T1247. The helper that reads what is playing has a check in which one player starts while three others change at full speed.

On a machine held to two processors it fails about one time in four, also when nothing else runs: 7 of 28 rounds (gh-51521923677, gh-51521977989). Some players are then never shown at all, not only late. On four processors it passed every time.

It may be the check, whose stand-in players use up the two processors. It may also be the helper: then a person on a slow computer could start a song and see nothing in the menu bar.

## Done when

- [ ] It is known why a player is never shown there: the helper, the stand-in players or the check's own time
- [ ] If it is the helper, a player that starts while others change at full speed is shown on two processors too, in 40 rounds of 40, and the old code fails there
- [ ] If it is the check, it says so in its text and no longer depends on the machine's speed
