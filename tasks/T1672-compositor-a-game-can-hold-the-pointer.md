---
id: T1672
title: Compositor: a game can hold the pointer and read the mouse's own movement
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T13:41Z
parent: T1668
---

## Goal

A game that is played with the mouse can hold the pointer and read how far the mouse moved.

In a 3D game the mouse turns the view. For that the pointer must not stop at the edge of the screen, and the game must hear the mouse's own movement and not a place on the screen.

Linux has two standard interfaces for it (pointer-constraints and relative-pointer). Our compositor offers neither, so such games cannot be played today, whatever store or anti-cheat they come with. Drawing and 3D programs use the same two.

It was found by the reading on games (T1668). Offering an interface to sandboxed apps by default is the owner's ruling, one at a time (D184).

## Done when

- [ ] The owner has ruled whether every app may be offered it, and when it may hold the pointer
- [ ] A test program turns its view without end, and the person can always get the pointer back
