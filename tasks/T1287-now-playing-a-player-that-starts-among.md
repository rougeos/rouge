---
id: T1287
title: Now playing: a player that starts among three busy ones is sometimes never shown on a slow machine
status: done
owner: t1287-player-start
area: kit
created: 2026-12-24
updated: 2026-12-24T08:49Z
---

## Goal

Found by the trials of T1247. The helper that reads what is playing has a check in which one player starts while three others change at full speed.

On a machine held to two processors it fails about one time in four, also when nothing else runs: 7 of 28 rounds (gh-51521923677, gh-51521977989). Some players are then never shown at all, not only late. On four processors it passed every time.

It may be the check, whose stand-in players use up the two processors. It may also be the helper: then a person on a slow computer could start a song and see nothing in the menu bar.

## Done when

- [x] It is known why a player is never shown there: the helper, the stand-in players or the check's own time
- [x] If it is the helper, a player that starts while others change at full speed is shown on two processors too, in 40 rounds of 40, and the old code fails there
- [ ] If it is the check, it says so in its text and no longer depends on the machine's speed

## Log

- 2026-12-24T07:00Z started
- 2026-12-24T07:01Z started
- 2026-12-24T07:01Z assigned: t1287-player-start
- 2026-12-24T07:02Z Read the check: what starts five times is a new helper process, not a player (the title has it the wrong way round). The other 28 players of the earlier paced flood are also still flooding during these five starts, so 31 speak, not 3.
  - Branch kit/t1287-player-start at 124f46b3ea with a temporary trace; hosted job gh-51532024587 measures it on 2 and 4 processors.
- 2026-12-24T07:10Z Cause found (gh-51532576323, temporary trace in the helper): it is the helper. A starting helper asks the bus for the owner of each player's name one at a time (32 players, 33 round trips), all within one 3 s bound. Each answer waits behind the signals queued to the helper.
  - 2 processors, 31 players speaking: 12 of 100 starts red. 8 said state unknown ('cannot list the players: no answer', right 4.4 to 6.7 s later); 4 were right but after more than 2 s, the list alone taking 1.9 to 2.4 s.
  - No read of a player ran into its 2 s bound.
  - Only 3 players speaking: 0 of 30 red, at most 0.35 s.
  - Repair: ask for the owners together.
- 2026-12-24T07:50Z Read by the coordinator at 31aeca1d1: the cause (33 answers one after another, each behind the signals that wait) and the repair (asked for together, in the list's order) are right, and the limits stay as they were. It goes into the ninth build when the remaining jobs have been read.
- 2026-12-24T08:04Z Repair pushed (owners asked for together) with a case that holds each owner answer back 0.2 s.
  - gh-51533366536, 2 processors: old helper 86 of 100 starts ok, new 200 of 200. The new case is red with the old helper, 3 of 3 runs.
  - One rest-0-wakeups red in 19 full runs has another cause: the long-running helper is still behind after the flood (gh-51540790213: a new player shown 8 s after 60 s of flood on 2 processors, 0.11 s on 4). The check now waits for the helper to be through it; final runs started.
- 2026-12-24T08:19Z Merged into the ninth build (kit/joint-i0, 424c7cddf). It lands when the last four jobs and the build's runs are read.
- 2026-12-24T08:48Z Final head a877e88ca, all green, waiting for the coordinator.
  - 2 processors: 32 of 32 full runs (gh-51541770104, gh-51541794076).
  - 4 processors: 20 of 20 on arm64 with cargo test (gh-51541819158), 20 of 20 on x86_64 (gh-51541843686).
  - Not repaired here: on 2 processors, 31 players speaking without end put the running helper behind. That is T1346.
- 2026-12-24T08:48Z checked: It is known why a player is never shown there: the helper, the stand-in players or the check's own time
- 2026-12-24T08:48Z checked: If it is the helper, a player that starts while others change at full speed is shown on two processors too, in 40 rounds of 40, and the old code fails there
- 2026-12-24T08:49Z checked: It is known why a player is never shown there: the helper, the stand-in players or the check's own time
- 2026-12-24T08:49Z checked: If it is the helper, a player that starts while others change at full speed is shown on two processors too, in 40 rounds of 40, and the old code fails there
- 2026-12-24T08:49Z done

## Result

On main in 175e31b88: the helper asked who each player is one after another, and fell behind; it asks for them together now. On 2 processors 200 of 200 starts are seen, 86 of 100 before; kit run 51544126181 (arm64 and macOS) and desktop run 51544130785 (both processors), read job by job.
