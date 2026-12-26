---
id: T719
title: Player helper: a bus that never answers must not hold it
status: done
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T17:20Z
---

## Goal

The player helper waits for the session bus's greeting with no limit, and does not look at its input meanwhile. If a bus takes the connection and never answers, the helper writes nothing and stays running after its app has gone.

Found while checking the artwork (T677), with a test bus that did just that. It is on main too.

## Done when

- [x] With a bus that takes the connection and never answers, the source says within a few seconds that there is no service
- [x] The helper ends when its app goes, at any moment of its start
- [x] A player that says something during every read of it keeps no other player from showing
  - the start ends after a bound, whatever is still being read
  - a read made stale is repeated a few times, then spaced
- [x] A read is told by the player's number, not by its owner's name alone
  - a player that goes and comes back on one connection is read afresh

## Log

- 2026-12-23T10:33Z Two more ways one player can hold the source, found by an outside reader of T677 on main's code; the same agent takes them here.
  - A player that says something during every read keeps the source from ever starting, for all players.
  - A player that goes and comes back on the same connection can be given the answer of a read begun before.
- 2026-12-23T10:37Z Two items for 'Done when', as asked, from the outside reader's findings 2 and 4 on T677. The tool has no command that adds an item, so they are here for the coordinator to put in:
  - A player that sends a change or a seek during every read of it does not keep the source from starting: the start ends after a bound, whatever is still being read. Today each such read is followed at once by another, with no bound, and no player is shown until it stops.
  - A read made stale is repeated a few times, then spaced.
  - A read is told by the player's number, not by its owner's name alone. Today a player that loses its last name and takes one again on the same connection, while it is being read, is given the answer begun before, and is not read afresh.
  - T677 puts the reads under way in one small type with its own test (Reads, helper/src/player.rs), where the last two belong.
- 2026-12-23T12:37Z started
- 2026-12-23T12:37Z Started, while T793's and T613's checks wait for the build machine. Branch kit/t719-player-start, on top of T793's, whose way of trying a bus again it shares.
- 2026-12-23T12:40Z Written and pushed on kit/t719-player-start, not compiled yet [skip ci].
  - Each step of the start has a limit of 3 seconds and is tried again after a pause, as the power helper does; the input's end ends the process at any moment.
  - The first line waits for one answer of each player there at the start, 2 seconds at most; a player that speaks during every read is read four times in a row, then twice a second.
  - A read is of a player by its number, so one that comes back on its connection is read afresh.
  - Its job follows T793's and T613's on the build machine.
- 2026-12-23T12:51Z Found for D408 (a player is shown by the app behind it, never by the name it gives itself): player.current passes on the player's own Identity as its name. On main no screen shows it; T555's branch does. A task of its own, after this one, with T613's names. Told the coordinator.
- 2026-12-23T13:47Z Its checks are in line on the build machine since 13:44Z (place 14 of 14).
- 2026-12-23T14:08Z The coordinator started a hosted run (arm64) of d74a238a, which is the first compile. The job on the build machine stays in line until that run has answered; a smaller one with repeats and faults put in comes after it.
- 2026-12-23T14:35Z First compile and checks (hosted run 51351662974, arm64): it builds, all unit tests and all of the player's and the power family's checks pass but one, and the rest of the run is green.
  - The one was the check's own mistake: a player that speaks at each read was read 12 times in 3 s, by the two helpers that follow it there. Corrected in 1ef5b2919.
  - Seen passing: a bus that comes later, one that never answers (told in 3.0 s, found 1.0 s after it was right), one that lets nobody follow it; the input closed at each of those moments (0.00 s); a player that speaks at each read holds up nobody (first value in 0.01 s).
  - Its job on the build machine is stopped. One job there, on T837's branch, will repeat the player's checks and put faults in, for T719, T825 and T837 together.
- 2026-12-23T14:52Z Ready for the coordinator's reading at 1ef5b291; its repeats and faults are in the joint job on the build machine (T837's log).
- 2026-12-23T15:17Z Accepted by the coordinator at 1ef5b2919. Its checks passed four times in a row on the build machine.
  - Of four faults put in on purpose, one is seen by name; two make the run hang or stop with no check named; one, a player told by its connection alone, is seen only by the unit test.
  - The repaired checks come with T825.
- 2026-12-23T17:01Z checked: With a bus that takes the connection and never answers, the source says within a few seconds that there is no service
- 2026-12-23T17:01Z checked: The helper ends when its app goes, at any moment of its start
- 2026-12-23T17:01Z checked: A player that says something during every read of it keeps no other player from showing
- 2026-12-23T17:01Z checked: A read is told by the player's number, not by its owner's name alone
- 2026-12-23T17:01Z It is on main (0d8aab129), and its four items hold there, each by its check in kit/system/tests/player.py: a bus that never answers, the input closed at each moment of the start, a player that speaks during every read, and one that comes back on its connection.
  - The last of these is made stricter by T825: it now shows that a read had begun before the player left, and that another follows its return.
- 2026-12-23T17:20Z done

## Result

On main (0d8aab129). The player's helper keeps its limits: a bus that never answers, a player that never stops changing, and it ends when its app goes.

Each of the four has its check in kit/system/tests/player.py.
