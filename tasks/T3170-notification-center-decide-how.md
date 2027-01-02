---
id: T3170
title: Notification Center: decide how notifications and the panel interact with games
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T01:00Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T1961
---

## Goal

Put a clear, cold-reader-checked decision card in the owner's Tasks inbox to decide how the Notification Center and notification banners should interact with games.

The owner, 2027-01-01: "Task to get in my inbox: decide how the notification center interacts with games."

Today (desktop/apps/shell-notices/src/rules.ts:31, T1961):
- While Game Mode is active (fullscreen game in front), only critical notifications show a banner; all others are saved in the Notification Center list.
- When Game Mode ends (or the user switches away from the game), the newest held-back notifications pop their banners.
- Per D488, the menu bar comes down over fullscreen windows.

Key choices to present cleanly (with concrete tradeoffs & recommendation):
1. Banners during a game: hold non-critical banners silently while Game Mode is active (only critical interrupts, like critically low battery / disk out) vs show all banners unless Do Not Disturb is on vs silence everything.
2. When leaving/ending a game: keep held notifications quietly in Notification Center with the unread dot (no banner burst when alt-tabbing or quitting a game, matching macOS Focus/DND) vs pop banners for the newest held-back ones (today's behavior).
3. Opening Notification Center over a fullscreen game (via top-right clock or Control-Command-N): allow opening over the game (and whether it pauses/releases pointer lock cleanly) vs block Notification Center while a fullscreen game is active.

## Choice

How should notifications behave around a full-screen game?

One thing would stay as it is. While you play, nothing pops up except four urgent warnings: the battery is almost empty, the disk is full, an external disk has a problem, or an app's latest changes may be lost. Everything else, a friend's message too, is kept in Notification Center.

Two things are yours to decide.

A. After the game. Today, each time you quit it or switch to another app, the newest three that came meanwhile pop up, one below the other. The alternative: nothing pops up, and a small new dot beside the clock says that something is waiting. It goes once you have opened Notification Center.

B. During the game. Today Notification Center cannot be opened over any full-screen app: a press on the clock does nothing, so you leave the game to read a message. The alternative: it opens over the right side of the game. The game keeps running and is not paused. A click on the game closes it, and you play on.

The lean is to the first: a quick look at another app brings no burst of old messages, and you can read one without leaving the game.

1. After a game, only the dot. During a game, Notification Center can be opened
2. After a game, only the dot. During a game, it stays closed
3. After a game, the newest three pop up. During a game, Notification Center can be opened
4. As today: after a game the newest three pop up, and during a game it stays closed

Lean: 1

## Done when

- [x] Cold-reader-checked decision card posted to the owner's Tasks inbox
- [ ] Owner's decision recorded and any changes to shell-notices / compositor / menu bar implemented and verified on both architectures

## Log

- 2027-01-02T01:00Z asked: How should notifications behave around a full-screen game? One thing would stay as it is. While you play, nothing pops up except four urgent warnings: the battery is almost empty, the disk is full, an external disk has a problem, or an app's latest changes may be lost. Everything else, a friend's message too, is kept in Notification Center. Two things are yours to decide. A. After the game. Today, each time you quit it or switch to another app, the newest three that came meanwhile pop up, one below the other. The alternative: nothing pops up, and a small new dot beside the clock says that something is waiting. It goes once you have opened Notification Center. B. During the game. Today Notification Center cannot be opened over any full-screen app: a press on the clock does nothing, so you leave the game to read a message. The alternative: it opens over the right side of the game. The game keeps running and is not paused. A click on the game closes it, and you play on. The lean is to the first: a quick look at another app brings no burst of old messages, and you can read one without leaving the game. (1: After a game, only the dot. During a game, Notification Center can be opened; 2: After a game, only the dot. During a game, it stays closed; 3: After a game, the newest three pop up. During a game, Notification Center can be opened; 4: As today: after a game the newest three pop up, and during a game it stays closed)
- 2027-01-02T01:00Z For whoever builds it. Read in the code before the question was written:
  - Held-back banners: rules.ts holds them while game mode is on, and the newest three come as it ends, about two seconds after the game is left
  - The goal's words were wrong in two points: the clock shows no dot today (only a screen reader hears 'new notifications'), and a press on the clock opens nothing over any full-screen window (D488's page, 'Not in it'; edge.rs, Why::FullScreen)
  - Opening it over a game ends the game's hold of the pointer; the click that closes it counts as the press that gives it back
  - The text was read by a cold reader, and changed by what it found unclear
- 2027-01-02T01:00Z checked: Cold-reader-checked decision card posted to the owner's Tasks inbox
