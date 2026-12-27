---
id: T1961
title: Desktop: a game is in front, the sign for it, and what waits meanwhile
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T05:05Z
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
