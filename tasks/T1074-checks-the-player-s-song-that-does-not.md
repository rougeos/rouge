---
id: T1074
title: Checks: the player's song that does not wait for its app is red now and then
status: in-progress
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-23T21:59Z
---

## Goal

Seen once, in run 51440004766 (unit and pictures, arm64), 2026-12-23: `FAIL player.a-song-does-not-wait-for-its-app: false, then "org.example.delta"`. The branch changed nothing of the player.

The check stands in for a bus that is slow to say whose a connection is. The song must be shown at once, with no app, and with its app once that is known.

Read in the code, not proven yet: the check is at fault, by an order and not by a time that is too short.

- The helper reads each player in a task of its own, and asks the bus whose connection it is once that player has answered.
- The stand-in holds everything on the bus from the first such question, for 3 seconds. When the playing player has not answered by then, its read ends unanswered after 2 seconds, and the helper says `unknown`, as it should.

## Done when

- [ ] The cause is shown with the check as it is: how often it is red on two busy processors, and red every time when the order is forced
- [ ] The check waits for what it needs and not for a time, and is green in repeats on two busy processors
- [ ] The new check is red when the helper does wait for the app

## Log

- 2026-12-23T21:59Z The repair is written: kit/t1074-player, bbe82036b. The check moves to where one player is alone on the bus, and the bus stays slow until the song was seen, so none of its three fixed times is left.
  - Being tried on two processors, hosted: main's check with the order forced both ways and under load (gh-51447931287); the new one under load, with a helper that waits for the app, and with one that never says it (gh-51447947406).
