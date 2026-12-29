---
id: T1961
title: Desktop: a game is in front, the sign for it, and what waits meanwhile
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-29T06:12Z
parent: T1668
---

## Goal

Game mode starts by itself when a game fills the screen. This is the desktop's half; the base system's is T1955.

The owner, 2026-12-27, answering T1668, point D: "Yes. It should allocate more resources to the game and throttle other programs."

What was put to the owner and accepted: it starts by itself, with a visible sign and a way to turn it off, and it holds back notifications and updates (D441).

The desktop's half:

- which full screen window counts as a game
- the sign, and the way to turn it off
- notifications wait until it ends, but for the critical ones
- the game's pictures go straight to the screen (T1567)
- one word to the base system: a game is in front, it has ended, and which app it is

The menu bar and the way back to the desktop work as in any full screen app (T1639).

It comes after the desktop's first pieces. A game that holds the pointer (T1672) comes before it.

## Done when

- [ ] The desktop knows when a game is in front and tells the base system, and says when it has ended, also when the game or the desktop stops by itself
- [ ] While it is on, notifications wait and a sign shows it, with a way to turn it off that the owner has seen in a design round
- [ ] A full screen game's pictures go straight to the screen, measured on a real machine

## Log

- 2026-12-27T15:31Z What the base's half looks like, agreed with its team on 2026-12-27:
  - The desktop starts one unit of the person's service manager when a game is in front, and stops it when it is not, or when the person turns it off. If the start fails, no sign is shown.
  - A game pad is no input for the compositor, so somebody who plays with a pad alone would see the screen dim and lock after ten minutes. While the mode is on, the game counts as an app that keeps the screen on, by name in the Keep Awake tile.
- 2026-12-27T16:57Z The base's half is on its way to main (the base system's thirteenth version): a unit of its own for each game, which is on while the unit runs.
  - Each stop makes the person's service manager read its units again. So we wait about two seconds before we stop it, and a short loss of the front (a notice, a glance at another window) never flips it.
- 2026-12-29T03:06Z assigned: t2414-reader-press
- 2026-12-29T03:11Z Read what is there, and sent the coordinator the page of the desktop's half; no code before its answer. Branch kit/t1961-game, from kit/joint-69.
  - Proposed: a game is an app from a sandbox whose installed entry has the category Game, with its window in front and full screen.
  - The sign, the waiting notices and the keep-awake line all follow the one thing that the service manager says: that the unit is active.
  - Found: a full screen game does not go straight to the screen today, as that way is switched off (T1567).
- 2026-12-29T03:14Z started
- 2026-12-29T03:27Z The first piece is written, on kit/t1961-game (5c6f5d2f1c), and in its first runs (gh-52440991552, gh-52441013048).
  - The compositor has the base's unit started for a game in front and full screen, and stopped in each case where that ends; the menu bar has a sign with one row, to turn it off for that game.
  - The game's app is taken from its sandbox and its installed entry (category Game), never from what a window says.
- 2026-12-29T04:19Z The first run of the compositor's check (gh-52440991552): build, unit tests, lint and the two neighbors green, five lines of the new check red. All five were the check's own fault.
  - Its stand-in for the menu bar read its feed only when it was asked to, and the compositor lets no game have the mode until the bar has read its state. The bar reads all the time now, and the cases where nothing may start come after the mode was seen on (85f0b89917).
  - The notices during a game are written on kit/t1961-notices: critical ones come, the others are in the list at once, and the newest three have their banners as the game ends. Eight faults put back were each caught by the unit tests.
  - Running now: the check with its six named faults, and the bar's and the notices' parts in the running desktop.
- 2026-12-29T04:24Z The piece is with the coordinator now: its author's session has ended, its runs go on, and the coordinator reads their results.
- 2026-12-29T06:08Z In the desktop's 70th build (kit/joint-70). Nothing is asked of its author; it waits for that build's whole runs.
- 2026-12-29T06:12Z assigned: kit-coordinator
