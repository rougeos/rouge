---
id: T2936
title: Now Playing: the next player comes with its panel already open
status: in-progress
owner: t2931-bar-panels
area: kit
created: 2026-12-31
updated: 2026-12-31T20:02Z
---

## Goal

Found while the song's own picture was built (T677).

When the panel is opened by a press, as a screen reader does it, and the player then goes, the press is kept until the pointer has been over the item and left. The next player's item then comes up with its panel out.

## Done when

- [ ] After the player whose panel was opened by a press has gone, the next player's item comes with its panel closed, with a check that is red without the repair

## Log

- 2026-12-31T19:59Z started
- 2026-12-31T19:59Z Started: reading the menu bar's Now Playing item.
- 2026-12-31T20:02Z Cause: a press with no pointer (a screen reader's) sets the panel wanted directly; when the player goes, only the pointer's places are forgotten, so the wish stays and the next player's item comes with its panel out. Added the check nowPlaying.next-player-comes-closed (commit f2d7f323c2); running it red on a hosted runner.
