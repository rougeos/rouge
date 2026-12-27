---
id: T1074
title: Checks: the player's song that does not wait for its app is red now and then
status: done
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-24T02:26Z
---

## Goal

Seen once, in run 51440004766 (unit and pictures, arm64), 2026-12-23: `FAIL player.a-song-does-not-wait-for-its-app: false, then "org.example.delta"`. The branch changed nothing of the player.

The check stands in for a bus that is slow to say whose a connection is. The song must be shown at once, with no app, and with its app once that is known.

Read in the code, not proven yet: the check is at fault, by an order and not by a time that is too short.

- The helper reads each player in a task of its own, and asks the bus whose connection it is once that player has answered.
- The stand-in holds everything on the bus from the first such question, for 3 seconds. When the playing player has not answered by then, its read ends unanswered after 2 seconds, and the helper says `unknown`, as it should.

## Done when

- [x] The cause is shown with the check as it is: how often it is red on two busy processors, and red every time when the order is forced
- [x] The check waits for what it needs and not for a time, and is green in repeats on two busy processors
- [x] The new check is red when the helper does wait for the app

## Log

- 2026-12-23T21:59Z The repair is written: kit/t1074-player, bbe82036b. The check moves to where one player is alone on the bus, and the bus stays slow until the song was seen, so none of its three fixed times is left.
  - Being tried on two processors, hosted: main's check with the order forced both ways and under load (gh-51447931287); the new one under load, with a helper that waits for the app, and with one that never says it (gh-51447947406).
- 2026-12-23T22:17Z The cause is shown. With main's check as it is, and the paused player asked about first, it is red every time with the very line of the run: false, then "org.example.delta" (9 of 9; gh-51447931287, gh-51450769062). With the playing player first it is green (9 of 9).
  - Left alone it was not red in 115 rounds on two processors, 90 of them beside 8 busy processes. In 2 of those 90 an answer was held back so, but the paused player's, which changes nothing. So it is rare, and load alone was not seen to make it red.
  - The new check, bbe82036b (gh-51447947406):
  - green in 115 of 115 rounds, 90 beside 8 busy processes; no player left without an answer
  - red with a helper that waits for the app as long as the bus takes (3 of 3), and with one that never says the app (3 of 3)
  - the whole file three times on two processors: 104 PASS, no FAIL, 135 to 151 s
  - a round takes 2.1 s and not 3.5
  - Ready to land: kit/t1074-player, bbe82036b. kit/t1074-trial never lands.
- 2026-12-23T22:17Z checked: The cause is shown with the check as it is: how often it is red on two busy processors, and red every time when the order is forced
- 2026-12-23T22:17Z checked: The check waits for what it needs and not for a time, and is green in repeats on two busy processors
- 2026-12-23T22:17Z checked: The new check is red when the helper does wait for the app
- 2026-12-23T22:17Z Read and accepted at bbe82036b. For the sixth tree.
- 2026-12-24T00:01Z In the sixth joint tree, whose full run is going; it closes when that lands.
- 2026-12-24T02:26Z done

## Result

On main in c82566945; kit run 51486420154 and desktop run 51480052883, read job by job (Linux arm64 and macOS).
