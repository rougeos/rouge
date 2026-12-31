---
id: T1955
title: Game mode: the game gets more of the computer, other programs less
status: done
owner: t274-smooth
area: os
created: 2026-12-27
updated: 2026-12-29T03:18Z
parent: T274
---

## Goal

When a game fills the screen, it gets more of the computer and other programs get less.

The owner, 2026-12-27, answering T1668, point D: "Yes. It should allocate more resources to the game and throttle other programs."

What was put to the owner and accepted: it starts by itself when a game fills the screen, with a visible sign and a way to turn it off. It holds back notifications and updates. The processor runs at full speed only when plugged in.

Our own interface still comes first (D182): the way back to the desktop and a volume key work at once, whatever the game does.

This task is the base's half: the game's share of the processor, the memory and the disk, what is held back, and the power mode. Knowing that a game is in front, the sign and the notifications are the desktop's half.

## Done when

- [x] Measured on the test PC with a real game or a stand-in for one, beside a build that takes every core: the game's frames with and without the mode
- [x] The words between the desktop and the base are agreed: a game is in front, it has ended
- [x] Other programs get less while it is on, and everything is as before when it ends, also when the game or the desktop crashes
- [x] Preparing an update waits while it is on

## Log

- 2026-12-27T14:57Z assigned: t274-smooth
- 2026-12-27T15:00Z started
- 2026-12-27T15:08Z Design, a draft of the words with Kit, and a trial pack are in build/t1955.
  - Nothing built.
  - The pack was tried end to end in a throwaway container; the test PC's run is the coordinator's.
- 2026-12-27T15:17Z Trial on the test PC: with the weight no frame was late, without it some were; the grouping alone and the performance mode changed nothing.
  - The page in build/t1955 is rewritten for the first version: one program and one unit of the person's manager.
  - The performance mode waits for a measurement on a laptop.
  - Nothing built.
- 2026-12-27T15:23Z The first version is accepted and is being built: one small program and one unit of the person's manager.
  - The desktop starts the unit when a game is in front, and stops it afterwards. Kit has the words (T1961).
  - In the trial the processor share alone kept every frame on time; the performance mode changed nothing and is left out until it is measured on a laptop.
  - The updater waits for a game 24 hours at most, counted by itself.
- 2026-12-27T15:40Z Built on base/game-mode, not yet pushed: the program, its two units, the updater's wait for a game (24 hours at most, counted by itself) and an image check (G28, in G3's machine).
  - Tried on a throwaway service manager: everything is given back when the unit is stopped, killed, the game ends or the desktop goes.
  - Two things learned: the idle lock is held by a child of the program, and giving back removes the run-time setting so the image's own value returns.
- 2026-12-27T15:44Z Pushed as base/game-mode (4c089e81c). Run 52132190224 has the G3 machine only, for the new check; the full run is asked of the coordinator after it.
- 2026-12-27T15:45Z The image check is renumbered G31 (G28 to G30 are taken), in a commit not yet pushed, so that the run under way is not stopped.
  - The screen not dimming or locking in a pad-only game is the desktop's part; the page and spec 34 say so.
- 2026-12-27T16:21Z Run 52132190224: the image check passed, all 13 of its checks (the weight set, the rest idle, no idle sleep, given back after a stop, a kill, the game's end and the desktop's death, an update put off and then run after 24 hours).
  - Its lint found the two units missing from the reserved list and not refusing one group of calls; fixed, and the check renamed G31. Pushed as 5b82f95dc, run 52136594610.
- 2026-12-27T17:52Z blocked: Built and accepted; waits for the thirteenth joint branch (run 52138384319) to land.
- 2026-12-27T18:37Z checked: Measured on the test PC with a real game or a stand-in for one, beside a build that takes every core: the game's frames with and without the mode
- 2026-12-27T18:37Z checked: The words between the desktop and the base are agreed: a game is in front, it has ended
- 2026-12-27T18:37Z checked: Other programs get less while it is on, and everything is as before when it ends, also when the game or the desktop crashes
- 2026-12-27T18:37Z checked: Preparing an update waits while it is on
- 2026-12-27T18:37Z done
- 2026-12-29T03:18Z For the desktop's half (T1961): an X11 game comes to the compositor from its X server's unit. Its own scope is found by the name: `rouge-x11@K.service` belongs to `app-flatpak-K.scope` (os/docs/x11-apps.md).
  - To do on our side, small: the game's X server gets the same share as the game.

## Result

Lands with the thirteenth joint branch (run 52138384319, green; test G31). The desktop's half, which starts the unit for the app in front, is T1961.
