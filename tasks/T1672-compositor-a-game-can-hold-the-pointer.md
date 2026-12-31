---
id: T1672
title: Compositor: a game can hold the pointer and read the mouse's own movement
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-31T03:26Z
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

## Answer

- 2026-12-31T00:18Z option 1: Yes, for every app, with these rules

## Done when

- [ ] The owner has ruled whether every app may be offered it, and when it may hold the pointer
- [ ] A test program turns its view without end, and the person can always get the pointer back

## Log

- 2026-12-27T05:05Z asked: May a game hold the mouse pointer? In a 3D game the mouse turns the view. For that the pointer has to disappear and stay in the game, and the game reads how far the mouse moved. Our desktop does not allow this yet, so no such game can be played. Drawing and 3D programs need the same. The rules I propose: - Only the window in front may do it, and only after you have clicked in it. - You always get the pointer back: every key that leads out of an app still works, and so does switching to another window. - The first time an app does it, a short line on the screen says how to get the pointer back. No question is asked. What an app could do with it: it learns how the mouse moves while its own window is in front, which it nearly knows today. At worst it is a nuisance, and one key ends it. The other ways: - Only for games: safer against a nuisance, but a 3D program that is not listed as a game would not work. - A question the first time: you decide for each app, but it comes up in the middle of a game's start. Shall we allow it? (1: Yes, for every app, with these rules; 2: Only for apps that our store lists as games; 3: Ask me the first time each app wants it; 4: Explain more)
- 2026-12-31T00:18Z answered: option 1 (Yes, for every app, with these rules)
- 2026-12-31T00:22Z started
- 2026-12-31T00:22Z The owner chose, 2026-12-31T00:18Z: "Yes, for every app, with these rules". It is recorded as D487, on the branch of the 83rd build.
- 2026-12-31T00:32Z Compositor half written on kit/t1672-pointer-lock (pointer_hold.rs, a small client, step pointer_hold); first hosted build running
- 2026-12-31T01:03Z Step pointer_hold passes on a hosted arm64 runner, pixman and gles (run gh-52874775918, about 7 s each); red proofs, clippy, tests and neighbouring steps running
- 2026-12-31T02:08Z Both processors: step green (arm64 gh-52880553212, x86_64 gh-52880572026), clippy and 811 tests green on arm64 (gh-52875511575); red proofs gh-52875481281, gh-52880553212 and one more running
- 2026-12-31T02:18Z Stage 1 ready for review on kit/t1672-pointer-lock; red proofs done (gh-52882864568, gh-52884063319). Left: the two lines for os/tests/offered-globals, the line on the screen, a real game, mouse and screen
- 2026-12-31T02:20Z Stage 1, a game may hold the pointer: handed in on kit/t1672-pointer-lock (df96b15bf3) and read by the coordinator
  - green on both processors: its own check, the neighbours, unit tests and clippy; each rule was seen to fail with it taken out
  - it is offered to every app, so it is read by two outside reviewers before it goes in. Aimed at Build 84
  - not tried: a real game, a real mouse, a game made for X11
  - next, stage 2: a line on the screen the first time an app holds the pointer, that says how to get out
- 2026-12-31T02:27Z Both readings of stage 1 are done, and their points are being repaired, each with its own check
  - most are about order: what ends a hold, when a press stops counting, and where the pointer stands afterwards
  - it goes in after the repairs are read again. Still aimed at Build 84
- 2026-12-31T03:26Z Follow-up on the held pointer: more checks and repairs on kit/t1672-pointer-lock (f8f9bf5e1f); step green on arm64 (gh-52892822573); clippy, tests and neighbours on both processors running
