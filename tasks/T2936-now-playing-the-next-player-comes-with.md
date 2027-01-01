---
id: T2936
title: Now Playing: the next player comes with its panel already open
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T02:46Z
---

## Goal

Found while the song's own picture was built (T677).

When the panel is opened by a press, as a screen reader does it, and the player then goes, the press is kept until the pointer has been over the item and left. The next player's item then comes up with its panel out.

## Done when

- [x] After the player whose panel was opened by a press has gone, the next player's item comes with its panel closed, with a check that is red without the repair

## Log

- 2026-12-31T19:59Z started
- 2026-12-31T19:59Z Started: reading the menu bar's Now Playing item.
- 2026-12-31T20:02Z Cause: a press with no pointer (a screen reader's) sets the panel wanted directly; when the player goes, only the pointer's places are forgotten, so the wish stays and the next player's item comes with its panel out. Added the check nowPlaying.next-player-comes-closed (commit f2d7f323c2); running it red on a hosted runner.
- 2026-12-31T21:42Z The repair is written (ff98144e79, 557e46ec81) and its check is being corrected (febc7c32aa), on the branch it shares with T2931. The same agent works on both.
- 2026-12-31T22:12Z The first repair (ff98144e79) did not turn the check green: in the check a press on a surface is the pointer's press, and the item that stays a moment after its player has gone still took that pointer. Second part of the repair (557e46ec81): the item of what has gone takes no pointer. The check moves the pointer off before the next player. Running it red and green on both processors.
- 2026-12-31T22:41Z Red and green on hosted arm64 and x86_64 at ff772f808b: with the two source files as on main the check failed 4 of 4 runs on each, with the repair it passed 4 of 4 on each.
- 2026-12-31T22:47Z Ready for the coordinator: kit/t2931-bar-panels at ff772f808b, kit and desktop workflows passed. Not tried: a press from a real screen reader.
- 2026-12-31T22:47Z assigned: kit-coordinator
- 2026-12-31T22:47Z Read by the coordinator and joined into build 88. The check was red 4 of 4 without the repair and green 4 of 4 with it, on both processors.
- 2026-12-31T22:48Z checked: After the player whose panel was opened by a press has gone, the next player's item comes with its panel closed, with a check that is red without the repair
- 2027-01-01T02:46Z done

## Result

On main with the 88th desktop build (ab0611d25c), green on both processors. The next player comes with its panel closed.
