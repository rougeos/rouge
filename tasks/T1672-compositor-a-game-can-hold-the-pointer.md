---
id: T1672
title: Compositor: a game can hold the pointer and read the mouse's own movement
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-27T05:05Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T1668
---

## Goal

A game that is played with the mouse can hold the pointer and read how far the mouse moved.

In a 3D game the mouse turns the view. For that the pointer must not stop at the edge of the screen, and the game must hear the mouse's own movement and not a place on the screen.

Linux has two standard interfaces for it (pointer-constraints and relative-pointer). Our compositor offers neither, so such games cannot be played today, whatever store or anti-cheat they come with. Drawing and 3D programs use the same two.

It was found by the reading on games (T1668). Offering an interface to sandboxed apps by default is the owner's ruling, one at a time (D184).

## Choice

May a game hold the mouse pointer?

In a 3D game the mouse turns the view. For that the pointer has to disappear and stay in the game, and the game reads how far the mouse moved. Our desktop does not allow this yet, so no such game can be played. Drawing and 3D programs need the same.

The rules I propose:
- Only the window in front may do it, and only after you have clicked in it.
- You always get the pointer back: every key that leads out of an app still works, and so does switching to another window.
- The first time an app does it, a short line on the screen says how to get the pointer back. No question is asked.

What an app could do with it: it learns how the mouse moves while its own window is in front, which it nearly knows today. At worst it is a nuisance, and one key ends it.

The other ways:
- Only for games: safer against a nuisance, but a 3D program that is not listed as a game would not work.
- A question the first time: you decide for each app, but it comes up in the middle of a game's start.

Shall we allow it?

1. Yes, for every app, with these rules
2. Only for apps that our store lists as games
3. Ask me the first time each app wants it
4. Explain more

Lean: 1

## Done when

- [ ] The owner has ruled whether every app may be offered it, and when it may hold the pointer
- [ ] A test program turns its view without end, and the person can always get the pointer back

## Log

- 2026-12-27T05:05Z asked: May a game hold the mouse pointer? In a 3D game the mouse turns the view. For that the pointer has to disappear and stay in the game, and the game reads how far the mouse moved. Our desktop does not allow this yet, so no such game can be played. Drawing and 3D programs need the same. The rules I propose: - Only the window in front may do it, and only after you have clicked in it. - You always get the pointer back: every key that leads out of an app still works, and so does switching to another window. - The first time an app does it, a short line on the screen says how to get the pointer back. No question is asked. What an app could do with it: it learns how the mouse moves while its own window is in front, which it nearly knows today. At worst it is a nuisance, and one key ends it. The other ways: - Only for games: safer against a nuisance, but a 3D program that is not listed as a game would not work. - A question the first time: you decide for each app, but it comes up in the middle of a game's start. Shall we allow it? (1: Yes, for every app, with these rules; 2: Only for apps that our store lists as games; 3: Ask me the first time each app wants it; 4: Explain more)
