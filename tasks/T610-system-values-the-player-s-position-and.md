---
id: T610
title: System values: the player's position and length
status: done
owner: t258-painter
area: kit
created: 2026-12-23
updated: 2026-12-23T04:51Z
---

## Goal

The bar's now playing panel (T555, step 3) has a row with the position in the track and its length, as the owner settled it in the prototype (T194). The system value player.current (T587) carries neither, so the running bar cannot draw that row.

The player family gains them: the track's length where the player gives one, and the position as a point in time (the position read, when it was read, the rate, whether it is moving), so that the bar advances it by itself and the helper never polls.

The bounds of T587 stand: nothing read on a timer, each read within 2 s, values cleaned and clamped (a length or position that is negative, absurd or not a number is 'unknown', never passed on), at most ten lines a second, 0 wakeups at rest.

A player with no length (a stream) or that does not answer for its position gives 'unknown' for it, and the bar then shows the player's name in that row.

## Done when

- [x] A short design read by the coordinator before it is built: the fields and their states, what is read and when (a track change, a state change, a seek), and the bounds
- [x] The helper gives length and position so; the stand-in player can seek, stream and lie; checks for each, 0 wakeups at rest kept
- [x] The package's source and README have the fields, with an example that advances the position in the app
- [x] changes.md has its entry, and the apps' coordinator is told

## Log

- 2026-12-23T03:34Z The short design is sent to the coordinator, and the field names are agreed with t194-overlays:
  - length: seconds or null.
  - position: {seconds, rate}, seconds as of the line's writing and rate 0 when not moving. In the package it becomes {seconds, rate, at}, where at is the app's performance.now() stamped as the line arrives, so no clock crosses processes.
  - Position is read at the first read, at a track change, a state change and a rate change. A Seeked signal is taken without a read.
  - At most one Position read in flight per player, and a seek storm is held to ten lines a second.
  - The stand-in learns to seek, to stream and to lie.
- 2026-12-23T03:35Z checked: A short design read by the coordinator before it is built: the fields and their states, what is read and when (a track change, a state change, a seek), and the bounds
- 2026-12-23T03:35Z The coordinator, 2026-12-23: the design is read and accepted.
  - length in seconds or null; position as seconds at the moment the line is written, with the rate, or null; the package stamps its own clock once as the line arrives, so the two processes share no clock.
  - Read at the first read, a track change, a state or rate change; a seek's signal carries its position; nothing on a timer; one read in flight a player, so a storm costs two reads.
  - Four points added: the stamp is kept with the value; a signalled position is validated like a read one; the README says a buffering player runs ahead in the app; the bar's timer runs only while the row is drawn.
- 2026-12-23T03:35Z The design is accepted by the coordinator, with four points:
  - at is stamped once, as the line arrives, and kept with the value;
  - a Seeked position is validated as a read one, and one from a player not shown writes no line;
  - the README says what the app's advancing cannot know (buffering);
  - the bar's timer runs only while the row is drawn (t194-overlays' part).
  - The build starts on kit/t610-player-position, from main.
- 2026-12-23T03:47Z First cut pushed to kit/t610-player-position (ef11424a, [skip ci]):
  - helper: length and position {seconds, rate} on the value; Position read with the player, at a change of track, state or rate; Seeked taken with no read; one read at a time a player; a new track's line waits a gap at most for its position.
  - stand-in: seeks (one or a thousand), streams, lies, holds or refuses a Position read.
  - package: length, position {seconds, rate, at}, at stamped once as the line comes; mediaPositionAt.
  - checks: 12 new cases in player.py, 5 unit tests in the helper, 2 package tests. The package's tests pass locally under Node.
  - One remote job started: build, unit tests, five rounds of player.py, the typecheck.
- 2026-12-23T03:58Z Remote job on ef11424a passed:
  - run.sh whole: build, cargo test, power, sound, player and licences, exit 0;
  - player.py 39 PASS in each of 5 rounds;
  - typecheck (tsc -p kit) clean; the package's 19 tests pass.
  - Measured in the container:
  - a pause lands at 31.429 s against 31.430 s advanced by the app;
  - 1000 seeks gave 31 lines (at most 33), the last 1.999 s;
  - a Position not answered gives null in 2.0 s, the rest standing;
  - at rest with a player playing, 0 wakeups.
  - The docs (both READMEs and changes.md) are committed as 4a5b451d. The stand-in's storm is now 1000 a second on average (c0f3b6e0); three more rounds are on the remote.
- 2026-12-23T03:58Z checked: The helper gives length and position so; the stand-in player can seek, stream and lie; checks for each, 0 wakeups at rest kept
- 2026-12-23T03:58Z checked: The package's source and README have the fields, with an example that advances the position in the app
- 2026-12-23T03:58Z checked: A short design read by the coordinator before it is built: the fields and their states, what is read and when (a track change, a state change, a seek), and the bounds
- 2026-12-23T04:04Z Three more rounds on c0f3b6e0 pass: player.py 39 PASS each. The storm is now 1000 seeks in 1.0 s, giving 11 lines (at most 13), the last 1.999 s. Head c0f3b6e0 is pushed with [skip ci], ready for the coordinator's reading and run. The changes.md entry is in; telling the apps' coordinator is left for the landing.
- 2026-12-23T04:05Z The coordinator read the build and accepted the choices beyond the design:
  - the 100 ms wait for a new track's position, not renewed;
  - a Position in PropertiesChanged passed over;
  - a length sent as a double taken;
  - the second argument of Source.read.
  - The coordinator started the hosted run on c0f3b6e0 and will land it. Nothing for me to do until then.
- 2026-12-23T04:05Z The coordinator, 2026-12-23: the agent's head c0f3b6e0 read (the helper, the package, the stand-in player, the checks, both READMEs, changes.md). Its remote jobs passed: the whole system check, the player's 39 cases in each of 8 rounds, the package's 19 tests.
  - Choices beyond the design accepted: a new track's line waits at most 100 ms for its position; a signalled Position is passed over; a length sent as a double is taken.
  - Hosted run started on both architectures. An earlier docs branch of the player (T587) conflicts with main in the CI notes; its two changes are folded into this branch as Markdown only.
- 2026-12-23T04:05Z origin/main is merged into kit/t610-player-position; the head is b6e986bf, [skip ci]. The merge changes nothing under kit/, so the code is the same as on c0f3b6e0, the hosted run's head. kit/t587-docs' two docs changes were already on main as 7f5f1ca3, so there was nothing to carry.
- 2026-12-23T04:51Z checked: changes.md has its entry, and the apps' coordinator is told
- 2026-12-23T04:51Z done

## Result

Landed on main as 59f3aee4: the media player's value has the track's length and its position (where it was, how fast it moves, when that was read), and an app advances the position itself while it draws it.

Checked on kit run 51243535770, green on both architectures: a player that lies, refuses or does not answer gives no number rather than a wrong one, and 1,000 seeks in a second are held to 11 lines.

Not checked: a real player's own timing on a real machine. The apps coordinator is told, and changes.md has the entry.
