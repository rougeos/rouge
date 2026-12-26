---
id: T1346
title: Now playing: the running helper keeps up when many players change at once on a slow computer
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T18:27Z
parent: T1287
---

## Goal

Found by T1287, whose repair is for a helper that starts. This is the helper that already runs.

On a computer held to two processors, 31 players that change without a pause send more than the helper reads. It falls behind: a new player was shown 8 seconds after the others had stopped (gh-51540790213). On four processors it was 0.11 seconds.

No real person has 31 players. But one app that misbehaves must not make the menu bar's player wrong or slow for all the others.

## Done when

- [ ] The running helper shows a player that starts while 31 others change at full speed within 2 s, on two processors, while they go on, in 40 rounds of 40; the old code fails there
- [x] What waits for the helper on its way stays small and does not grow with time, measured over 60 s on two and on four processors
- [x] A player that changes as often as a real one does is shown as quickly as before, and at rest nothing wakes the helper

## Log

- 2026-12-24T08:51Z started
- 2026-12-24T08:52Z Branch kit/t1346-player-flood from 7c9c491a4. Read zbus 5.19: every rule has a bounded queue, and a full one stops the socket reader, method answers included. Measuring where the time goes, one player and 31, on 2 and 4 processors: job gh-51549684468 (temporary counters, not committed).
- 2026-12-24T08:59Z Measured (gh-51549684468). The helper spends about 8.5 us a signal, about 5 in the library and 3.5 in our reading of the body; the session bus and the players spend about as much each. One player: it keeps up, a newcomer in 0.02 to 0.10 s. 31 on 2 processors: 69,000 a second, a newcomer after 2.7 s; on 4 it keeps up. A shape was sent to the coordinator.
- 2026-12-24T08:59Z Waiting for kit-coordinator's answer on the shape.
- 2026-12-24T09:03Z Built (ecaac563a): each kept player has its own rule; one over 200 signals at once and 100 a second is muted and read twice a second, followed again after 1 s, doubling to 32 s. First run of the whole check on 2 and 4 processors: gh-51551447333.
- 2026-12-24T09:23Z gh-51551447333: on 2 and 4 processors a new player among 31 at full speed in 0.06 s, the helper using 0.2 s of processor in 5 s; 427 pass and 1 fail, an old test of the reads, since put right. Started: the whole check on arm64 (gh-51554791247) and x86_64 (gh-51554807753), the old helper and faults put in (gh-51554823468), 40 rounds and 60 s (gh-51554839510).
- 2026-12-24T09:50Z Head cdf9d78d5. Whole check: arm64 428 of 428 on 2 and on 4 processors (gh-51554791247); x86_64 428 of 428 on 4, and on 2 one red that is not the player's (apps.written-to-without-end, T1358) (gh-51554807753). Clippy: nothing in the files changed; 4 findings in other files of the helper.
  - 40 of 40 new players among 31 at full speed within 2 s on 2 processors (most 0.14 s) and on 4; what waits on its way does not grow over 60 s (gh-51554839510).
  - The old helper fails the new cases, on 2.9 to 4.9 s of processor in 5 s. It did not fail the 2 s on this runner (gh-51554823468, gh-51554839510), though it had on another (2.7 s, gh-51549684468).
- 2026-12-24T09:50Z checked: What waits for the helper on its way stays small and does not grow with time, measured over 60 s on two and on four processors
- 2026-12-24T09:50Z checked: A player that changes as often as a real one does is shown as quickly as before, and at rest nothing wakes the helper
- 2026-12-24T09:50Z Sent the report to kit-coordinator. Waiting to be read and landed.
- 2026-12-24T18:27Z done

## Result

On main in 7969241bc: the helper has one rule on the session bus for each player it follows. One that changes without end is muted and read twice a second; the others are heard as before; kit run 51562471688 and desktop run 51562476324, both processors and macOS, and kit run 51640088752 on the tree that landed, read job by job.
Item 1 stays open on purpose: the running helper showed the new player in 40 rounds of 40, but the old one was not shown to fail there within the 2 s on that runner.
